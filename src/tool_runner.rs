//! Optional, bounded execution of explicitly registered client tools.
//!
//! Callbacks run only after a complete Messages response (or terminal SSE
//! collection), never from partial input JSON. Tool results contain strings or
//! supported content blocks; arbitrary JSON is encoded as text. See Anthropic's
//! [tool-runner workflow](https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-runner),
//! verified 2026-10-03. This community runner has its own explicit safety budgets
//! and does not claim every official SDK convenience.
//!
//! A slow tool can run in the background while the model carries on, which is how
//! [async tools](https://platform.claude.com/docs/en/agents-and-tools/tool-use/async-tools)
//! work. See [`ToolRegistry::run_in_background`].

use crate::{
    builders::message_builder::validate_model_options,
    error::{AnthropicError, Result},
    models::{
        ContentBlock, ExtraFields, Message, MessageRequest, MessageResponse, ReplayUnknownPolicy,
        Resumption, ResumptionState, Role, StopReason, Tool, ToolChoice, ToolResultContent,
        ToolResultStatus, Usage,
    },
    types::RequestOptions,
    Client,
};
use futures::{future::BoxFuture, FutureExt, StreamExt};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::watch;

mod background;
mod cancellation;
mod execution;
mod gate;
mod options;
mod registry;
mod result;
mod turns;
mod user_code;

use background::BackgroundCalls;
pub use cancellation::ToolRunnerCancellation;
use gate::Gate;
pub use options::{CallbackErrorPolicy, CompactionReplayPolicy, ToolCall, ToolRunnerOptions};
use registry::RegisteredTool;
pub use registry::ToolRegistry;
pub use result::{ToolRunnerResult, ToolRunnerTermination};
use turns::TurnState;
use user_code::UserCode;

type ExecutionHook = Arc<dyn Fn(ToolCall) -> BoxFuture<'static, Result<()>> + Send + Sync>;
type PreparedCalls = Vec<(ToolCall, RegisteredTool)>;
type RunFailure = (ToolRunnerTermination, Option<AnthropicError>);
type RunResult<T> = std::result::Result<T, RunFailure>;

/// Bounded orchestration for explicitly registered client tools.
#[derive(Clone)]
pub struct ToolRunner {
    client: Client,
    registry: ToolRegistry,
    options: ToolRunnerOptions,
    cancellation: ToolRunnerCancellation,
    hook: Option<ExecutionHook>,
}
impl ToolRunner {
    /// Construct a runner with validated finite limits.
    pub fn new(client: Client, registry: ToolRegistry, options: ToolRunnerOptions) -> Result<Self> {
        options.validate()?;
        Ok(Self {
            client,
            registry,
            options,
            cancellation: ToolRunnerCancellation::new(),
            hook: None,
        })
    }
    /// Attach an explicit cancellation token.
    pub fn with_cancellation(mut self, cancellation: ToolRunnerCancellation) -> Self {
        self.cancellation = cancellation;
        self
    }
    /// Call an async user hook before execution. All calls in a turn are checked
    /// and approved before any callback of that turn starts. No interactive
    /// approval is implicit.
    ///
    /// An error of the hook, or one that takes too long, ends the run, whatever
    /// [`ToolRunnerOptions::callback_errors`] says.
    pub fn with_execution_hook<F, Fut>(mut self, hook: F) -> Self
    where
        F: Fn(ToolCall) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        self.hook = Some(Arc::new(move |call| hook(call).boxed()));
        self
    }
    /// Execute ordinary Messages turns. Missing tool choice defaults to `auto`;
    /// explicit caller settings and model/thinking configuration are retained.
    ///
    /// ```rust,no_run
    /// use serde_json::json;
    /// use threatflux_anthropic_sdk::{Client, models::{MessageRequest, Tool, ToolResultContent},
    ///     tool_runner::{ToolRegistry, ToolRunner, ToolRunnerOptions}};
    /// # async fn example() -> threatflux_anthropic_sdk::Result<()> {
    /// let mut registry = ToolRegistry::new();
    /// registry.register(Tool::new("lookup", "Look up a value", json!({"type":"object"})),
    ///     |input| if input.is_object() { Ok(()) } else {
    ///         Err(threatflux_anthropic_sdk::AnthropicError::invalid_input("object required"))
    ///     },
    ///     |_input| async { Ok(ToolResultContent::Text("explicit callback result".into())) })?;
    /// let runner = ToolRunner::new(Client::from_env()?, registry, ToolRunnerOptions::default())?;
    /// let result = runner.run(MessageRequest::new().max_tokens(256)
    ///     .add_user_message("Look up a value"), None).await;
    /// println!("{:?}", result.termination);
    /// # Ok(()) }
    /// ```
    ///
    /// # Panics
    ///
    /// A panic in a callback or in the execution hook reaches the caller. By then
    /// the run has stopped its other callbacks and dropped all that they held. That
    /// is not so for a caller that drops the run itself: the callbacks are told to
    /// stop, but one that runs in the background may take a moment longer.
    pub async fn run(
        &self,
        request: MessageRequest,
        options: Option<RequestOptions>,
    ) -> ToolRunnerResult {
        self.run_mode(request, options, false).await
    }
    /// Collect each streaming turn through terminal `message_stop`, then execute
    /// callbacks. An incomplete SSE response never invokes a tool.
    pub async fn run_streaming(
        &self,
        request: MessageRequest,
        options: Option<RequestOptions>,
    ) -> ToolRunnerResult {
        self.run_mode(request, options, true).await
    }
    async fn run_mode(
        &self,
        mut request: MessageRequest,
        options: Option<RequestOptions>,
        streaming: bool,
    ) -> ToolRunnerResult {
        let mut result = ToolRunnerResult {
            messages: request.messages.clone(),
            responses: Vec::new(),
            usage: Vec::new(),
            started_calls: Vec::new(),
            completed_calls: Vec::new(),
            unsent_results: Vec::new(),
            termination: ToolRunnerTermination::InvalidRequest,
            error: None,
        };
        let deadline = tokio::time::Instant::now() + self.options.overall_timeout;
        request.stream = Some(streaming);
        let background = self.add_tools(&mut request);
        let validation = self
            .validate_definitions(&request)
            .and_then(|()| validate_model_options(&request));
        if let Err(error) = validation {
            result.error = Some(error);
            return result;
        }
        let calls = BackgroundCalls::new(&request, background, self, deadline);
        let gate = calls.gate.clone();
        let mut state = TurnState::new(&request, calls);
        let run_loop = self.run_loop(request, options, streaming, &mut result, &mut state);
        let mut run_loop = UserCode::new(run_loop.boxed(), gate.clone());
        let termination = tokio::select! {
            biased;
            () = self.cancellation.cancelled() => ToolRunnerTermination::Cancelled,
            () = tokio::time::sleep_until(deadline) => ToolRunnerTermination::OverallTimeout,
            ended = run_loop.run() => ended.unwrap_or(ToolRunnerTermination::CallbackFailed),
        };
        drop(run_loop);
        result.termination = gate.settle(&mut result, termination);
        state.background.close(&mut result).await;
        result.answer_unstarted_calls();
        // Not before, since the caller may rely on all callbacks being gone by then.
        gate.resume_panic();
        result
    }
    /// Offer the registered tools unless the caller chose their own. Returns
    /// whether one of the offered tools runs in the background.
    fn add_tools(&self, request: &mut MessageRequest) -> bool {
        if request.tools.is_none() && !self.registry.is_empty() {
            request.tools = Some(self.registry.definitions());
        }
        let background = self.offers_background_tool(request);
        if let Some(tools) = request.tools.as_mut().filter(|_| background) {
            if !tools.iter().any(background::is_wait_tool) {
                tools.push(Tool::wait());
            }
        }
        if request.tool_choice.is_none()
            && request
                .tools
                .as_ref()
                .is_some_and(|tools| !tools.is_empty())
        {
            request.tool_choice = Some(ToolChoice::Auto);
        }
        background
    }
    fn offers_background_tool(&self, request: &MessageRequest) -> bool {
        request
            .tools
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(|tool| self.registry.tools.get(&tool.name))
            .any(|tool| tool.background)
    }
    fn validate_definitions(&self, request: &MessageRequest) -> Result<()> {
        let mut seen = HashSet::new();
        for tool in request.tools.as_deref().unwrap_or_default() {
            if !tool.is_toolset() && !seen.insert(&tool.name) {
                return Err(AnthropicError::invalid_input("duplicate offered tool name"));
            }
            if tool.is_client() {
                let registered = self.registry.tools.get(&tool.name).ok_or_else(|| {
                    AnthropicError::invalid_input("offered client tool is not registered")
                })?;
                if tool != &registered.definition {
                    return Err(AnthropicError::invalid_input(
                        "offered client tool differs from registered definition",
                    ));
                }
            }
        }
        Ok(())
    }
}
