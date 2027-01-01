use super::*;

/// Index, ID and result of a call. Without a result the gate knows why.
pub(super) type ExecutedCall = (usize, String, Option<ContentBlock>);

#[derive(Default)]
struct CompletedTurn {
    blocks: Vec<(usize, ContentBlock)>,
    message_index: Option<usize>,
}
impl CompletedTurn {
    fn record(
        &mut self,
        result: &mut ToolRunnerResult,
        index: usize,
        id: String,
        block: ContentBlock,
    ) {
        result.completed_calls.push(id.clone());
        self.place(result, index, attach_tool_id(block, id));
    }

    fn place(&mut self, result: &mut ToolRunnerResult, index: usize, block: ContentBlock) {
        self.blocks.push((index, block));
        self.blocks.sort_by_key(|(index, _)| *index);
        let message_index = *self.message_index.get_or_insert_with(|| {
            let index = result.messages.len();
            result.messages.push(Message::new(Role::User, Vec::new()));
            index
        });
        // Persist before the next await so interruption retains completed external work.
        result.messages[message_index].content =
            self.blocks.iter().map(|(_, block)| block.clone()).collect();
    }
}

impl ToolRunner {
    pub(super) async fn approve_calls(
        &self,
        prepared: &PreparedCalls,
        gate: &Gate,
    ) -> RunResult<()> {
        self.check_stopped(gate)?;
        if let Some(hook) = &self.hook {
            for (call, _) in prepared {
                self.check_stopped(gate)?;
                let limit = self.options.call_timeout;
                let mut approval = UserCode::new(hook(call.clone()), gate.clone());
                let ended = tokio::time::timeout(limit, approval.run()).await;
                drop(approval);
                self.check_stopped(gate)?;
                let approval = match ended {
                    Ok(Some(approval)) => approval,
                    // The hook panicked, so the check above has failed already.
                    Ok(None) => Ok(()),
                    Err(_) => Err(AnthropicError::timeout(limit)),
                };
                approval.map_err(|error| (ToolRunnerTermination::CallbackFailed, Some(error)))?;
            }
        }
        Ok(())
    }

    fn check_cancelled(&self) -> RunResult<()> {
        if self.cancellation.is_cancelled() {
            return Err((ToolRunnerTermination::Cancelled, None));
        }
        Ok(())
    }

    /// Goes before every request and before each piece of the caller's code that
    /// `Gate::admit` does not cover.
    pub(super) fn check_stopped(&self, gate: &Gate) -> RunResult<()> {
        self.check_cancelled()?;
        gate.check_open()
    }

    pub(super) async fn execute_calls(
        &self,
        prepared: PreparedCalls,
        result: &mut ToolRunnerResult,
        background: &mut BackgroundCalls,
    ) -> RunResult<()> {
        self.check_stopped(&background.gate)?;
        let mut completed = CompletedTurn::default();
        let mut foreground = Vec::with_capacity(prepared.len());
        // Refuse a note that is too long before any callback of the turn starts.
        for (call, _) in prepared
            .iter()
            .filter(|(call, tool)| in_background(call, tool))
        {
            background.check_running_note(call)?;
        }
        for (index, (call, tool)) in prepared.into_iter().enumerate() {
            if in_background(&call, &tool) {
                let running = background.start(self, call, tool);
                completed.place(result, index, running);
            } else {
                foreground.push((index, call, tool));
            }
        }
        let ended_the_run = {
            let mut execution = futures::stream::iter(foreground)
                .map(|(index, call, tool)| {
                    self.execute_one(index, call, tool, background.gate.clone())
                })
                .buffer_unordered(background.parallel)
                .boxed();
            // Dropped before `execution`, whose callbacks hold slots.
            let guard = background.gate.shut_on_drop();
            loop {
                match execution.next().await {
                    Some((index, id, Some(block))) => completed.record(result, index, id, block),
                    Some((_, _, None)) => break true,
                    None => {
                        guard.disarm();
                        break false;
                    }
                }
                self.check_cancelled()?;
            }
        };
        // The other callbacks are gone by now, so a panic of theirs counts too.
        if ended_the_run {
            background.gate.check()?;
        }
        Ok(())
    }

    pub(super) async fn execute_one(
        &self,
        index: usize,
        call: ToolCall,
        tool: RegisteredTool,
        gate: Gate,
    ) -> ExecutedCall {
        // Held until the gate knows about a failure.
        let _slot = gate.slots.acquire().await.expect("slots are never closed");
        if !gate.admit(&call.id) {
            return (index, call.id, None);
        }
        let limit = self.options.call_timeout;
        let callback = async move { (tool.callback)(call.input).await };
        let mut callback = UserCode::new(callback.boxed(), gate.clone());
        let ended = tokio::time::timeout(limit, callback.run()).await;
        let outcome = match (ended, callback.release()) {
            (Ok(Some(outcome)), true) => outcome,
            (Err(_), true) => Err(AnthropicError::timeout(limit)),
            _ => return (index, call.id, None),
        };
        let block = self
            .make_result_block(outcome)
            .map_err(|(termination, error)| gate.close((termination, Some(error))))
            .ok();
        (index, call.id, block)
    }

    fn make_result_block(
        &self,
        outcome: Result<ToolResultContent>,
    ) -> std::result::Result<ContentBlock, (ToolRunnerTermination, AnthropicError)> {
        let (content, is_error) = match outcome {
            Ok(ToolResultContent::Json(value)) => {
                (ToolResultContent::Text(value.to_string()), false)
            }
            Ok(content) => (content, false),
            Err(_) if self.options.callback_errors == CallbackErrorPolicy::ReturnSanitizedError => {
                (
                    ToolResultContent::Text("Tool execution failed".into()),
                    true,
                )
            }
            Err(error) => return Err((ToolRunnerTermination::CallbackFailed, error)),
        };
        check_result_size(&content, self.options.max_result_bytes)?;
        let block = ContentBlock::ToolResult {
            tool_use_id: "pending".into(),
            content: Some(content),
            is_error: Some(is_error),
            extra: ExtraFields::new(),
        };
        block
            .checked_replay(&Role::User, self.options.unknown_content)
            .map_err(|error| (ToolRunnerTermination::UnsupportedReplay, error))
    }
}

/// Code that the model runs cannot take an early answer, so its calls are not
/// run in the background.
fn in_background(call: &ToolCall, tool: &RegisteredTool) -> bool {
    tool.background && call.direct
}

/// Apply `max_result_bytes` to the content of one result for the model.
pub(super) fn check_result_size(
    content: &ToolResultContent,
    max_bytes: usize,
) -> std::result::Result<(), (ToolRunnerTermination, AnthropicError)> {
    let bytes = serde_json::to_vec(content).map_err(|error| {
        (
            ToolRunnerTermination::UnsupportedReplay,
            AnthropicError::from(error),
        )
    })?;
    if bytes.len() > max_bytes {
        return Err((
            ToolRunnerTermination::ResultLimit,
            AnthropicError::invalid_input("tool result exceeds configured byte limit"),
        ));
    }
    Ok(())
}

pub(super) fn attach_tool_id(mut block: ContentBlock, id: String) -> ContentBlock {
    if let ContentBlock::ToolResult { tool_use_id, .. } = &mut block {
        *tool_use_id = id;
    }
    block
}
