use super::{background::has_unfinished_server_call, *};

pub(super) struct TurnState {
    seen_ids: HashSet<String>,
    offered: HashSet<String>,
    /// Calls accepted so far; a background callback may start later.
    accepted: usize,
    pub(super) background: BackgroundCalls,
}
impl TurnState {
    pub(super) fn new(request: &MessageRequest, background: BackgroundCalls) -> Self {
        let seen_ids = request
            .messages
            .iter()
            .flat_map(|message| &message.content)
            .filter_map(|block| match block {
                ContentBlock::ToolUse { id, .. } => Some(id.clone()),
                _ => None,
            })
            .collect();
        let mut offered: HashSet<String> = request
            .tools
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter(|tool| tool.is_client())
            .map(|tool| tool.name.clone())
            .collect();
        if background.enabled {
            offered.insert(background::WAIT_TOOL.to_owned());
        }
        Self {
            seen_ids,
            offered,
            accepted: 0,
            background,
        }
    }
}

impl ToolRunner {
    pub(super) async fn run_loop(
        &self,
        mut request: MessageRequest,
        options: Option<RequestOptions>,
        streaming: bool,
        result: &mut ToolRunnerResult,
        started: &StartedCalls,
        state: &mut TurnState,
    ) -> ToolRunnerTermination {
        for _ in 0..self.options.max_turns {
            if let Err(failure) = self.check_stopped(&state.background.gate) {
                return result.stop(failure);
            }
            request.messages = result.messages.clone();
            if let Err(failure) = self
                .run_turn(&request, options.clone(), streaming, result, started, state)
                .await
            {
                return result.stop(failure);
            }
        }
        ToolRunnerTermination::TurnLimit
    }

    async fn run_turn(
        &self,
        request: &MessageRequest,
        options: Option<RequestOptions>,
        streaming: bool,
        result: &mut ToolRunnerResult,
        started: &StartedCalls,
        state: &mut TurnState,
    ) -> RunResult<()> {
        let response = self
            .receive_turn(request.clone(), options, streaming)
            .await
            .map_err(|error| (ToolRunnerTermination::TransportFailed, Some(error)))?;
        result.record_response(&response);
        if state.background.enabled && response.content.is_empty() {
            // An empty turn in the history can keep the model from reporting a late result.
            result.messages.pop();
        }
        // Before anything can end the run, so that no `wait` stays unanswered.
        state.background.take_waits(client_calls(&response));
        // A callback may have ended the run while the request was under way.
        state.background.gate.check()?;
        if let Some(termination) = response_termination(response.stop_reason.as_ref()) {
            if termination == ToolRunnerTermination::EndTurn && state.background.has_open_calls() {
                self.check_replay(&response)?;
                return state.background.deliver(result, None).await;
            }
            return Err((termination, None));
        }
        let prepared = self.prepare_turn(request, &response, state)?;
        // Hold a `wait` call only if nothing else needs the next request.
        let limit = if prepared.is_empty() && !has_unfinished_server_call(&response) {
            state.background.wait_limit()
        } else {
            Some(Duration::ZERO)
        };
        self.approve_calls(&prepared, &state.background.gate)
            .await?;
        self.execute_calls(prepared, result, started, &mut state.background)
            .await?;
        state.background.deliver(result, limit).await
    }

    async fn receive_turn(
        &self,
        request: MessageRequest,
        options: Option<RequestOptions>,
        streaming: bool,
    ) -> Result<MessageResponse> {
        if streaming {
            self.client
                .messages()
                .create_stream(request, options)
                .await?
                .collect_message()
                .await
        } else {
            self.client.messages().create(request, options).await
        }
    }

    fn check_replay(&self, response: &MessageResponse) -> RunResult<()> {
        if response
            .content
            .iter()
            .any(|block| matches!(block, ContentBlock::Compaction { .. }))
            && self.options.compaction == CompactionReplayPolicy::Reject
        {
            return Err((ToolRunnerTermination::UnsupportedReplay, None));
        }
        response
            .to_conversation_message(self.options.unknown_content)
            .map_err(|error| (ToolRunnerTermination::UnsupportedReplay, Some(error)))?;
        Ok(())
    }

    fn prepare_turn(
        &self,
        request: &MessageRequest,
        response: &MessageResponse,
        state: &mut TurnState,
    ) -> RunResult<PreparedCalls> {
        self.check_replay(response)?;
        let calls = client_calls(response);
        if calls.is_empty() {
            return Err((ToolRunnerTermination::NoClientToolCalls, None));
        }
        state.accepted += calls
            .iter()
            .filter(|call| !state.background.is_wait(call))
            .count();
        if state.accepted > self.options.max_tool_calls {
            return Err((ToolRunnerTermination::CallLimit, None));
        }
        self.prepare_calls(calls, request.tool_choice.as_ref(), state)
    }

    fn prepare_calls(
        &self,
        calls: Vec<ToolCall>,
        choice: Option<&ToolChoice>,
        state: &mut TurnState,
    ) -> RunResult<PreparedCalls> {
        let mut prepared = Vec::with_capacity(calls.len());
        for call in calls {
            validate_call_allowed(&call, choice, state)
                .map_err(|error| (ToolRunnerTermination::InvalidToolCall, Some(error)))?;
            if state.background.is_wait(&call) {
                continue;
            }
            let tool = self
                .registry
                .tools
                .get(&call.name)
                .expect("offered registered tool")
                .clone();
            (tool.validator)(&call.input)
                .map_err(|error| (ToolRunnerTermination::InvalidToolCall, Some(error)))?;
            prepared.push((call, tool));
        }
        Ok(prepared)
    }
}

fn client_calls(response: &MessageResponse) -> Vec<ToolCall> {
    response
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::ToolUse {
                id,
                name,
                input,
                extra,
            } => Some(ToolCall {
                id: id.clone(),
                name: name.clone(),
                input: input.clone(),
                direct: extra
                    .get("caller")
                    .is_none_or(|caller| caller.is_null() || caller["type"] == "direct"),
            }),
            _ => None,
        })
        .collect()
}

fn validate_call_allowed(
    call: &ToolCall,
    choice: Option<&ToolChoice>,
    state: &mut TurnState,
) -> Result<()> {
    if call.id.is_empty()
        || !state.seen_ids.insert(call.id.clone())
        || !state.offered.contains(&call.name)
        || choice.is_some_and(|choice| choice.kind() == "none")
        || choice
            .and_then(ToolChoice::forced_tool_name)
            .is_some_and(|name| name != call.name)
    {
        return Err(AnthropicError::invalid_input(
            "unknown, disabled, duplicate, or mismatched tool invocation",
        ));
    }
    Ok(())
}

fn response_termination(reason: Option<&StopReason>) -> Option<ToolRunnerTermination> {
    Some(match reason {
        Some(StopReason::ToolUse) => return None,
        Some(StopReason::EndTurn) => ToolRunnerTermination::EndTurn,
        Some(StopReason::StopSequence) => ToolRunnerTermination::StopSequence,
        Some(StopReason::Refusal) => ToolRunnerTermination::Refusal,
        Some(StopReason::MaxTokens) => ToolRunnerTermination::MaxTokens,
        Some(StopReason::PauseTurn) => ToolRunnerTermination::PauseTurn,
        Some(StopReason::ModelContextWindowExceeded) => {
            ToolRunnerTermination::ContextWindowExceeded
        }
        Some(StopReason::ServerTimeout) => ToolRunnerTermination::ServerTimeout,
        Some(StopReason::Compaction) => ToolRunnerTermination::Compaction,
        Some(StopReason::SchemaEnforcementFailed) => ToolRunnerTermination::SchemaEnforcementFailed,
        Some(StopReason::Unknown(reason)) => {
            ToolRunnerTermination::UnknownStopReason(reason.clone())
        }
        None => ToolRunnerTermination::MissingStopReason,
    })
}
