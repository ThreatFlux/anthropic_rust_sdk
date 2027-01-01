use super::{
    background::{add_results, result_id},
    *,
};

/// Why a bounded tool run stopped. Details and usage remain in its result.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolRunnerTermination {
    /// Natural completion.
    EndTurn,
    /// A configured stop sequence ended generation.
    StopSequence,
    /// The model refused.
    Refusal,
    /// The response hit its generation limit.
    MaxTokens,
    /// Server tools paused; automatic continuation is not attempted.
    PauseTurn,
    /// The context window was exhausted.
    ContextWindowExceeded,
    /// The API's server time limit was reached.
    ServerTimeout,
    /// The response was a compaction summary, not an answer.
    Compaction,
    /// The output did not match the requested schema; none of its calls ran.
    SchemaEnforcementFailed,
    /// An unfamiliar reason is returned verbatim.
    UnknownStopReason(String),
    /// A complete response had no stop reason.
    MissingStopReason,
    /// Maximum model turns reached.
    TurnLimit,
    /// The next complete batch of calls would exceed the call limit.
    CallLimit,
    /// Caller cancellation.
    Cancelled,
    /// The whole-run deadline expired.
    OverallTimeout,
    /// Registered callback or execution-hook failure.
    CallbackFailed,
    /// Invalid or incompatible request configuration.
    InvalidRequest,
    /// A tool was unknown, duplicated, disabled, or failed input validation.
    InvalidToolCall,
    /// A response cannot be safely replayed under the selected policy.
    UnsupportedReplay,
    /// `tool_use` was returned without a client tool invocation.
    NoClientToolCalls,
    /// A model request failed: the client or the API refused it, HTTP failed, or
    /// the response was incomplete or could not be read.
    TransportFailed,
    /// A callback's content, or one of the runner's own notes, is above the
    /// configured byte limit.
    ResultLimit,
}

/// A complete or partial run. Callback/transport failures do not discard state.
#[derive(Debug)]
#[non_exhaustive]
pub struct ToolRunnerResult {
    /// Recorded conversation, including the original request, complete assistant
    /// blocks, and every completed result. A call that never started has an error
    /// result here that says so, and a background call that was stopped while it ran
    /// has a failed result. Neither goes for a turn that paused with a token, as said
    /// below. Interrupted runs may still omit results for other calls that started;
    /// reconcile the IDs in `started_calls` before resuming the conversation.
    ///
    /// If the last response came with a resumption token, nothing follows its turn
    /// here, not even results for its calls, because the API takes the token only for
    /// such a history. Run these messages again with
    /// [`Resumption::from_token`](crate::models::Resumption::from_token) to continue
    /// the turn. To send a new user message instead, start it with a result for each
    /// call of the turn. In both cases, see `unsent_results` too.
    pub messages: Vec<Message>,
    /// Complete received response snapshots, with original metadata and usage.
    pub responses: Vec<MessageResponse>,
    /// Per-turn usage, kept separate rather than merging incompatible metadata.
    pub usage: Vec<Usage>,
    /// IDs whose callbacks started. Interrupted callbacks may already have had
    /// external side effects, so callers must not blindly retry these IDs.
    pub started_calls: Vec<String>,
    /// IDs whose callbacks completed successfully or produced sanitized errors.
    pub completed_calls: Vec<String>,
    /// Final results of background calls from earlier turns, if the last response
    /// came with a resumption token. They cannot go into `messages`, which has to end
    /// with the paused turn. Put them into the next user message that you write
    /// yourself, after the turn was continued or instead of continuing it. Empty in
    /// every other case.
    pub unsent_results: Vec<ContentBlock>,
    /// Stop cause. If a background callback had already ended the run, that is the
    /// cause, whatever came of a request under way. Only `Cancelled` goes first,
    /// and then `error` still holds the callback's error.
    pub termination: ToolRunnerTermination,
    /// A local failure, never automatically copied into prompts or logs.
    pub error: Option<AnthropicError>,
}
impl ToolRunnerResult {
    /// Add a response to the history. An empty one gets a message only if
    /// `keep_empty` is set and nothing can continue it.
    pub(super) fn record_response(&mut self, response: &MessageResponse, keep_empty: bool) {
        self.usage.push(response.usage.clone());
        self.responses.push(response.clone());
        let content = response.content.clone();
        let is_left_out = content.is_empty() && (!keep_empty || self.can_be_resumed());
        match self.messages.last_mut() {
            // The response continues this turn, and a turn is one message.
            Some(last) if last.role == Role::Assistant => last.content.extend(content),
            _ if is_left_out => {}
            _ => self.messages.push(Message::new(Role::Assistant, content)),
        }
    }

    /// The calls of the turn that the latest response ended, in a history that ends
    /// with that turn. After a continued pause, that includes the calls from before.
    pub(super) fn turn_calls(&self) -> Vec<&ContentBlock> {
        match self.messages.last() {
            Some(turn) if turn.role == Role::Assistant => self.calls_of(turn),
            _ => Vec::new(),
        }
    }

    fn calls_of<'a>(&self, turn: &'a Message) -> Vec<&'a ContentBlock> {
        // With the resumption beta, which adds this field to every response, the API
        // skips a call that comes before a fallback.
        let skips = self
            .responses
            .last()
            .is_some_and(|response| response.extra.contains_key("incomplete_content"));
        let is_fallback = |block: &ContentBlock| matches!(block, ContentBlock::Fallback { .. });
        let start = turn.content.iter().rposition(is_fallback).filter(|_| skips);
        turn.content[start.unwrap_or_default()..]
            .iter()
            .filter(|block| matches!(block, ContentBlock::ToolUse { .. }))
            .collect()
    }

    /// Whether the latest response came with a token that continues its turn.
    pub(super) fn can_be_resumed(&self) -> bool {
        let details = self.responses.last().map(|response| &response.stop_details);
        let state = details
            .and_then(Option::as_ref)
            .and_then(|details| details.resumption.as_ref());
        matches!(
            state,
            Some(ResumptionState::Available { .. } | ResumptionState::AvailableOnOtherModel { .. })
        )
    }

    /// Answer the calls of the latest turn that never started, since the API
    /// refuses a history with an unanswered call. A paused turn stays as it is.
    pub(super) fn answer_unstarted_calls(&mut self) {
        if self.can_be_resumed() {
            return;
        }
        let (turn, sent) = match self.messages.as_slice() {
            [.., turn, sent] if sent.role == Role::User => (turn, sent.content.as_slice()),
            [.., turn] => (turn, &[][..]),
            _ => return,
        };
        // Without a response, the turn is the caller's own.
        if turn.role != Role::Assistant || self.responses.is_empty() {
            return;
        }
        let answers = self
            .calls_of(turn)
            .into_iter()
            .filter_map(|block| match block {
                ContentBlock::ToolUse {
                    id, name, extra, ..
                } => Some((id, name, extra.get("toolset_name"))),
                _ => None,
            })
            .filter(|(id, ..)| !self.started_calls.contains(id))
            .filter(|(id, ..)| !sent.iter().any(|block| result_id(block) == Some(id)))
            .map(|(id, name, toolset)| {
                let answer = unstarted_result(id, name);
                match toolset.and_then(Value::as_str) {
                    Some(toolset) => answer.with_toolset_name(toolset),
                    None => answer,
                }
            })
            .collect();
        add_results(&mut self.messages, answers);
    }

    pub(super) fn stop(&mut self, failure: RunFailure) -> ToolRunnerTermination {
        self.error = failure.1;
        failure.0
    }

    /// Sum the authoritative per-turn token totals using wide counters. Thinking
    /// details and compaction iteration usage are not double-counted.
    pub fn total_tokens(&self) -> u64 {
        self.usage
            .iter()
            .map(|usage| {
                u64::from(usage.input_tokens)
                    + u64::from(usage.cache_creation_input_tokens)
                    + u64::from(usage.cache_read_input_tokens)
                    + u64::from(usage.output_tokens)
            })
            .sum()
    }
    /// The final received response, including a partial-run response if present.
    pub fn last_response(&self) -> Option<&MessageResponse> {
        self.responses.last()
    }
}

/// The final result of a call whose callback never started.
pub(super) fn unstarted_result(id: &str, name: &str) -> ContentBlock {
    ContentBlock::tool_error(
        id,
        format!("{name} was not started, because the run ended first."),
    )
}
