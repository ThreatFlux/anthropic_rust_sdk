use super::{execution::ExecutedCall, result::unstarted_result, *};
use tokio::{
    sync::Semaphore,
    task::{JoinError, JoinSet},
    time::Instant,
};

pub(super) const WAIT_TOOL: &str = "wait";

/// The calls of one run that were answered before their callbacks ended.
///
/// Dropping this aborts the callbacks that still run.
pub(super) struct BackgroundCalls {
    /// Whether the request offers a tool that runs in the background.
    pub(super) enabled: bool,
    /// How many callbacks may run at once: `max_parallel_calls`, or one if the
    /// request turns off parallel tool use.
    pub(super) parallel: usize,
    /// Has `parallel` slots, shared by both kinds of callbacks of the run.
    pub(super) gate: Gate,
    tasks: JoinSet<ExecutedCall>,
    /// ID and tool name of each call without a final result in the transcript.
    open: Vec<(String, String)>,
    /// The latest response's `wait` calls, until they are answered.
    waits: Vec<ToolCall>,
    max_wait: Option<Duration>,
    max_result_bytes: usize,
}
impl BackgroundCalls {
    pub(super) fn new(
        request: &MessageRequest,
        enabled: bool,
        runner: &ToolRunner,
        deadline: Instant,
    ) -> Self {
        let max_wait = request
            .tools
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|tool| is_wait_tool(tool))
            .and_then(|tool| seconds(tool.extra.get("max_wait_seconds")));
        let choice = request.tool_choice.as_ref();
        let parallel = match choice.and_then(ToolChoice::disable_parallel_tool_use) {
            Some(true) => 1,
            _ => runner
                .options
                .max_parallel_calls
                .min(Semaphore::MAX_PERMITS),
        };
        Self {
            enabled,
            parallel,
            gate: Gate::new(parallel, deadline, runner.cancellation.clone()),
            tasks: JoinSet::new(),
            open: Vec::new(),
            waits: Vec::new(),
            max_wait,
            max_result_bytes: runner.options.max_result_bytes,
        }
    }

    pub(super) fn is_wait(&self, call: &ToolCall) -> bool {
        self.enabled && call.name == WAIT_TOOL
    }

    /// Keep the `wait` calls of the latest response. The next message answers
    /// them, or `close` does if the run ends first.
    pub(super) fn take_waits(&mut self, calls: Vec<ToolCall>) {
        self.waits = calls
            .into_iter()
            .filter(|call| self.is_wait(call))
            .collect();
    }

    pub(super) fn has_open_calls(&self) -> bool {
        !self.open.is_empty()
    }

    pub(super) fn check_running_note(&self, call: &ToolCall) -> RunResult<()> {
        self.check_size(running_note(call))
    }

    fn check_size(&self, note: String) -> RunResult<()> {
        execution::check_result_size(&ToolResultContent::Text(note), self.max_result_bytes)
            .map_err(|(termination, error)| (termination, Some(error)))
    }

    /// Start a callback and return the block that answers its call for now.
    pub(super) fn start(
        &mut self,
        runner: &ToolRunner,
        call: ToolCall,
        tool: RegisteredTool,
    ) -> ContentBlock {
        let running = ContentBlock::tool_result_with_status(
            &call.id,
            running_note(&call),
            ToolResultStatus::Running,
        );
        self.open.push((call.id.clone(), call.name.clone()));
        let (runner, gate) = (runner.clone(), self.gate.clone());
        self.tasks
            .spawn(async move { runner.execute_one(0, call, tool, gate).await });
        running
    }

    /// The longest that the unanswered `wait` calls may be held.
    pub(super) fn wait_limit(&self) -> Option<Duration> {
        self.waits
            .iter()
            .filter_map(|call| seconds(call.input.get("timeout_seconds")))
            .chain(self.max_wait)
            .min()
    }

    /// Wait up to `limit` for a call to end, then add every result that is
    /// ready to the transcript and answer the `wait` calls.
    pub(super) async fn deliver(
        &mut self,
        result: &mut ToolRunnerResult,
        limit: Option<Duration>,
    ) -> RunResult<()> {
        if !self.enabled {
            return Ok(());
        }
        let held = Instant::now();
        let first = match limit {
            Some(limit) => tokio::time::timeout(limit, self.tasks.join_next())
                .await
                .unwrap_or_default(),
            None => self.tasks.join_next().await,
        };
        // No await from here on, so an interruption cannot lose a result.
        let mut ended = Vec::from_iter(first);
        while let Some(next) = self.tasks.try_join_next() {
            ended.push(next);
        }
        let mut late = Vec::new();
        for ended in ended {
            late.extend(self.finish(result, ended));
        }
        let mut failure = self.gate.check().err();
        let answer = self.wait_answer(!late.is_empty(), held.elapsed());
        if failure.is_none() && !self.waits.is_empty() {
            failure = self.check_size(answer.clone()).err();
        }
        if let Some(failure) = failure {
            // `close` answers the `wait` calls.
            add_results(&mut result.messages, late);
            return Err(failure);
        }
        self.add_late_results(result, late, &answer);
        Ok(())
    }

    /// Stop the callbacks that still run and give each open call a final result,
    /// so that the transcript can be continued later. The result says whether the
    /// call had started.
    pub(super) async fn close(&mut self, result: &mut ToolRunnerResult) {
        self.tasks.abort_all();
        let mut late = Vec::new();
        while let Some(ended) = self.tasks.join_next().await {
            late.extend(self.finish(result, ended));
        }
        // No callback runs any more, so this is every call that ever started.
        result.started_calls = self.gate.started_calls();
        late.extend(self.open.drain(..).map(|(id, name)| {
            if !result.started_calls.contains(&id) {
                return unstarted_result(&id, &name);
            }
            ContentBlock::tool_result_with_status(
                id,
                format!("{name} ended without a result. Its outcome is unknown."),
                ToolResultStatus::Failed,
            )
        }));
        if result.can_be_resumed() {
            result.unsent_results = late;
            return;
        }
        let answer = self.wait_answer(!late.is_empty(), Duration::ZERO);
        self.add_late_results(result, late, &answer);
    }

    /// The result of a call, unless it was aborted or ended the run.
    fn finish(
        &mut self,
        result: &mut ToolRunnerResult,
        ended: std::result::Result<ExecutedCall, JoinError>,
    ) -> Option<ContentBlock> {
        let (_, id, block) = match ended {
            Ok(call) => call,
            Err(error) => {
                // An aborted callback can still panic when it is dropped.
                if let Ok(panic) = error.try_into_panic() {
                    self.gate.close_after_panic(panic);
                }
                return None;
            }
        };
        let block = block?;
        self.open.retain(|(open, _)| *open != id);
        result.completed_calls.push(id.clone());
        Some(execution::attach_tool_id(block, id))
    }

    fn wait_answer(&self, result_arrived: bool, held: Duration) -> String {
        if result_arrived {
            "A result arrived.".to_owned()
        } else if self.has_open_calls() {
            format!("No news. The wait ended after {} seconds.", held.as_secs())
        } else {
            "No call is running.".to_owned()
        }
    }

    fn add_late_results(
        &mut self,
        result: &mut ToolRunnerResult,
        late: Vec<ContentBlock>,
        answer: &str,
    ) {
        let answers = self
            .waits
            .drain(..)
            .map(|call| ContentBlock::tool_result(call.id, Some(answer.to_owned())));
        add_results(&mut result.messages, answers.chain(late).collect());
    }
}
impl Drop for BackgroundCalls {
    /// Before the tasks are aborted one by one, and the first one frees its slot.
    ///
    /// There is a panic left here only if the caller dropped the run.
    fn drop(&mut self) {
        self.gate.shut();
        self.gate.resume_panic();
    }
}

fn running_note(call: &ToolCall) -> String {
    format!(
        "{} is running in the background. Its result will follow.",
        call.name
    )
}

pub(super) fn is_wait_tool(tool: &Tool) -> bool {
    tool.tool_type
        .as_deref()
        .is_some_and(|kind| kind.starts_with("wait_"))
}

/// Whether the API still has to run a server or MCP call of this response. It
/// does so on the next request, which a held `wait` call would delay.
pub(super) fn has_unfinished_server_call(response: &MessageResponse) -> bool {
    let blocks: Vec<Value> = response
        .content
        .iter()
        .filter_map(|block| serde_json::to_value(block).ok())
        .collect();
    blocks
        .iter()
        .filter(|block| block["type"] == "server_tool_use" || block["type"] == "mcp_tool_use")
        .any(|call| {
            !blocks
                .iter()
                .any(|block| block["tool_use_id"] == call["id"])
        })
}

fn seconds(value: Option<&Value>) -> Option<Duration> {
    Duration::try_from_secs_f64(value?.as_f64()?).ok()
}

/// Add results to the user message that follows the latest response. One message
/// holds one result for each call, so a newer result replaces the older one.
pub(super) fn add_results(messages: &mut Vec<Message>, blocks: Vec<ContentBlock>) {
    if blocks.is_empty() {
        return;
    }
    if messages.last().is_none_or(|last| last.role != Role::User) {
        messages.push(Message::new(Role::User, Vec::new()));
    }
    let sent = &mut messages.last_mut().expect("a user message").content;
    for block in blocks {
        match sent
            .iter_mut()
            .find(|older| result_id(older) == result_id(&block))
        {
            Some(older) => *older = block,
            None => sent.push(block),
        }
    }
}

pub(super) fn result_id(block: &ContentBlock) -> Option<&str> {
    match block {
        ContentBlock::ToolResult { tool_use_id, .. } => Some(tool_use_id),
        _ => None,
    }
}
