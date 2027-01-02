//! Builder for constructing message requests

use crate::builders::common::{
    FluentBuilder, ParameterBuilder, PresetConfig, ValidatedBuilder, ValidationUtils,
};
use crate::models::{
    common::{ContentBlock, DocumentSource, ImageSource, Metadata, Role, Tool, ToolChoice},
    message::{
        Message, MessageRequest, OutputConfig, OutputEffort, PresetSampling, Resumption,
        ThinkingConfig,
    },
};
use std::path::Path;

/// Builder for constructing message requests with a fluent API
///
/// Preset sampling values (from [`ParameterBuilder::creative`] and the other
/// presets) are resolved when the request is built: they are kept only when
/// the final model is known to accept sampling parameters. They are sent only
/// under API version `2023-06-01`, because `2026-10-21`, the default, has no
/// sampling parameters. Values set explicitly with [`MessageBuilder::temperature`],
/// [`MessageBuilder::top_p`] or [`MessageBuilder::top_k`] are kept for any model,
/// and the client refuses them under `2026-10-21`. A preset that comes after them
/// replaces the temperature and top-p.
#[derive(Debug, Clone)]
pub struct MessageBuilder {
    request: MessageRequest,
    /// What a preset asked for, pending the final model choice.
    preset_sampling: PresetSampling,
}

impl MessageBuilder {
    /// Create a new message builder
    pub fn new() -> Self {
        Self {
            request: MessageRequest::new(),
            preset_sampling: PresetSampling::default(),
        }
    }

    /// Create a message builder with a specific model
    pub fn with_model(model: impl Into<String>) -> Self {
        Self::new().model(model)
    }

    /// Set the model
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.request.model = model.into();
        self
    }

    /// Set max tokens
    pub fn max_tokens(mut self, max_tokens: u32) -> Self {
        self.request.max_tokens = max_tokens;
        self
    }

    /// Set a plain-text system prompt
    pub fn system(mut self, system: impl Into<String>) -> Self {
        self.request = self.request.system(system);
        self
    }

    /// Set a system prompt as a single cached (ephemeral) text block
    pub fn system_cached(mut self, system: impl Into<String>) -> Self {
        self.request = self.request.system_cached(system);
        self
    }

    /// Set a structured system prompt from cacheable text blocks
    pub fn system_blocks(mut self, blocks: Vec<crate::models::message::SystemBlock>) -> Self {
        self.request = self.request.system_blocks(blocks);
        self
    }

    /// Enable automatic prompt caching of the last cacheable block
    pub fn auto_cache(mut self) -> Self {
        self.request = self.request.auto_cache();
        self
    }

    /// Add a refusal-fallback model (Claude Fable 5)
    pub fn add_fallback(mut self, model: impl Into<String>) -> Self {
        self.request = self.request.add_fallback(model);
        self
    }

    /// Set temperature. A value outside 0.0 to 1.0 becomes the nearest limit.
    ///
    /// An explicit value is kept for any model. Current models such as the default
    /// Claude Haiku 5.5 reject non-default values; see
    /// [`crate::config::models::supports_sampling_parameters`]. API version
    /// `2026-10-21`, the default, has no sampling parameters, and the client returns
    /// `InvalidInput` for them. Use [`crate::ApiVersion::V2023_06_01`] to send one.
    pub fn temperature(mut self, temperature: f32) -> Self {
        self.request = self.request.temperature(temperature);
        self.preset_sampling.temperature = None;
        self
    }

    /// Set top-p. A value outside 0.0 to 1.0 becomes the nearest limit.
    ///
    /// The model and API version have to accept it; see [`MessageBuilder::temperature`].
    pub fn top_p(mut self, top_p: f32) -> Self {
        self.request = self.request.top_p(top_p);
        self.preset_sampling.top_p = None;
        self
    }

    /// Set top-k
    ///
    /// The model and API version have to accept it; see [`MessageBuilder::temperature`].
    pub fn top_k(mut self, top_k: u32) -> Self {
        self.request.top_k = Some(top_k);
        self
    }

    /// Enable streaming
    pub fn stream(mut self) -> Self {
        self.request.stream = Some(true);
        self
    }

    /// Disable streaming (default)
    pub fn no_stream(mut self) -> Self {
        self.request.stream = Some(false);
        self
    }

    /// Add a stop sequence
    pub fn stop_sequence(mut self, stop: impl Into<String>) -> Self {
        self.request
            .stop_sequences
            .get_or_insert_with(Vec::new)
            .push(stop.into());
        self
    }

    /// Add multiple stop sequences
    pub fn stop_sequences(mut self, stops: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let sequences = self.request.stop_sequences.get_or_insert_with(Vec::new);
        sequences.extend(stops.into_iter().map(|s| s.into()));
        self
    }

    /// Add a tool
    pub fn tool(mut self, tool: Tool) -> Self {
        self.request.tools.get_or_insert_with(Vec::new).push(tool);
        self
    }

    /// Add multiple tools
    pub fn tools(mut self, tools: impl IntoIterator<Item = Tool>) -> Self {
        let tool_list = self.request.tools.get_or_insert_with(Vec::new);
        tool_list.extend(tools);
        self
    }

    /// Add a simple function tool
    pub fn function_tool(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
    ) -> Self {
        let tool = Tool::new(name, description, parameters);
        self.request.tools.get_or_insert_with(Vec::new).push(tool);
        self
    }

    /// Set tool choice
    pub fn tool_choice(mut self, tool_choice: ToolChoice) -> Self {
        self.request.tool_choice = Some(tool_choice);
        self
    }

    /// Require tool use (any tool)
    pub fn require_tool_use(mut self) -> Self {
        self.request.tool_choice = Some(ToolChoice::Any);
        self
    }

    /// Require specific tool
    pub fn require_tool(mut self, tool_name: impl Into<String>) -> Self {
        self.request.tool_choice = Some(ToolChoice::Tool {
            name: tool_name.into(),
        });
        self
    }

    /// Set metadata
    pub fn metadata(mut self, metadata: Metadata) -> Self {
        self.request.metadata = Some(metadata);
        self
    }

    /// Set user ID in metadata
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        let metadata = self.request.metadata.unwrap_or_default();
        self.request.metadata = Some(metadata.with_user_id(user_id));
        self
    }

    /// Add custom metadata field
    pub fn custom_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        let metadata = self.request.metadata.unwrap_or_default();
        self.request.metadata = Some(metadata.with_custom(key, value));
        self
    }

    /// Set service tier (e.g. `auto`, `standard_only`)
    pub fn service_tier(mut self, tier: impl Into<String>) -> Self {
        self.request.service_tier = Some(tier.into());
        self
    }

    /// Set inference geography routing preference
    pub fn inference_geo(mut self, inference_geo: impl Into<String>) -> Self {
        self.request.inference_geo = Some(inference_geo.into());
        self
    }

    /// Set output configuration.
    pub fn output_config(mut self, output_config: OutputConfig) -> Self {
        self.request.output_config = Some(output_config);
        self
    }

    /// Constrain the output to a JSON schema. Other output settings, such as the
    /// effort, are kept.
    pub fn output_json_schema(mut self, schema: serde_json::Value) -> Self {
        self.request = self.request.output_json_schema(schema);
        self
    }

    /// Set container configuration object as raw JSON
    pub fn container(mut self, container: serde_json::Value) -> Self {
        self.request.container = Some(container);
        self
    }

    /// Set context management configuration object as raw JSON
    pub fn context_management(mut self, context_management: serde_json::Value) -> Self {
        self.request.context_management = Some(context_management);
        self
    }

    /// Set MCP server configuration list as raw JSON objects
    pub fn mcp_servers(mut self, mcp_servers: Vec<serde_json::Value>) -> Self {
        self.request.mcp_servers = Some(mcp_servers);
        self
    }

    /// Add one MCP server configuration object
    pub fn add_mcp_server(mut self, mcp_server: serde_json::Value) -> Self {
        self.request
            .mcp_servers
            .get_or_insert_with(Vec::new)
            .push(mcp_server);
        self
    }

    /// Add a message
    pub fn message(mut self, message: Message) -> Self {
        self.request.messages.push(message);
        self
    }

    /// Add multiple messages
    pub fn messages(mut self, messages: impl IntoIterator<Item = Message>) -> Self {
        self.request.messages.extend(messages);
        self
    }

    /// Add a user message with text
    pub fn user(mut self, text: impl Into<String>) -> Self {
        self.request.messages.push(Message::user(text));
        self
    }

    /// Add an assistant message with text
    pub fn assistant(mut self, text: impl Into<String>) -> Self {
        self.request.messages.push(Message::assistant(text));
        self
    }

    /// Add a user message with image
    pub fn user_with_image(
        mut self,
        text: impl Into<String>,
        image_data: Vec<u8>,
        media_type: impl Into<String>,
    ) -> Self {
        let image_source = ImageSource::from_bytes(media_type, &image_data);
        let mut message = Message::user(text);
        message.content.push(ContentBlock::image(image_source));
        self.request.messages.push(message);
        self
    }

    /// Add a user message with base64 image
    pub fn user_with_base64_image(
        mut self,
        text: impl Into<String>,
        base64_data: impl Into<String>,
        media_type: impl Into<String>,
    ) -> Self {
        let image_source = ImageSource::base64(media_type, base64_data);
        let mut message = Message::user(text);
        message.content.push(ContentBlock::image(image_source));
        self.request.messages.push(message);
        self
    }

    /// Add a user message with image from file path
    pub async fn user_with_image_file(
        self,
        text: impl Into<String>,
        image_path: impl AsRef<Path>,
    ) -> Result<Self, crate::error::AnthropicError> {
        let path = image_path.as_ref();
        let image_data = tokio::fs::read(path).await.map_err(|e| {
            crate::error::AnthropicError::file_error(format!("Failed to read image: {}", e))
        })?;

        let media_type = mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string();

        Ok(self.user_with_image(text, image_data, media_type))
    }

    /// Add a user message with a document source.
    pub fn user_with_document(mut self, text: impl Into<String>, source: DocumentSource) -> Self {
        let mut message = Message::user(text);
        message.content.push(ContentBlock::document(source));
        self.request.messages.push(message);
        self
    }

    /// Add a user message with base64 document content.
    pub fn user_with_base64_document(
        self,
        text: impl Into<String>,
        base64_data: impl Into<String>,
        media_type: impl Into<String>,
    ) -> Self {
        let source = DocumentSource::base64(media_type, base64_data);
        self.user_with_document(text, source)
    }

    /// Add a user message with a document URL.
    pub fn user_with_document_url(
        self,
        text: impl Into<String>,
        document_url: impl Into<String>,
    ) -> Self {
        let source = DocumentSource::url(document_url);
        self.user_with_document(text, source)
    }

    /// Add a user message with an uploaded document file id.
    pub fn user_with_document_file_id(
        self,
        text: impl Into<String>,
        file_id: impl Into<String>,
    ) -> Self {
        let source = DocumentSource::file(file_id);
        self.user_with_document(text, source)
    }

    /// Add a user message with document bytes from a local file path.
    pub async fn user_with_document_file(
        self,
        text: impl Into<String>,
        document_path: impl AsRef<Path>,
    ) -> Result<Self, crate::error::AnthropicError> {
        use base64::prelude::*;

        let path = document_path.as_ref();
        let bytes = tokio::fs::read(path).await.map_err(|e| {
            crate::error::AnthropicError::file_error(format!("Failed to read document: {}", e))
        })?;
        let media_type = mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string();
        let data = BASE64_STANDARD.encode(bytes);

        Ok(self.user_with_base64_document(text, data, media_type))
    }

    /// Add conversation history. A system entry replaces the system prompt, so only
    /// the last one counts.
    pub fn conversation(mut self, messages: &[(Role, &str)]) -> Self {
        for (role, content) in messages {
            match role {
                Role::User => self = self.user(*content),
                Role::Assistant => self = self.assistant(*content),
                Role::System => {
                    // System messages are handled as system prompt, not in conversation
                    self = self.system(*content);
                }
            }
        }
        self
    }

    /// Create a simple question-answer conversation
    pub fn qa(mut self, question: impl Into<String>, previous_context: Option<&str>) -> Self {
        if let Some(context) = previous_context {
            self = self.system(context);
        }
        self.user(question)
    }

    /// Add conversation history, like [`MessageBuilder::conversation`]
    pub fn chat(self, messages: &[(Role, &str)]) -> Self {
        self.conversation(messages)
    }

    /// Add a tool use result
    pub fn tool_result(
        mut self,
        tool_use_id: impl Into<String>,
        result: impl Into<String>,
    ) -> Self {
        let content_block = ContentBlock::tool_result(tool_use_id, Some(result.into()));
        let message = Message::new(Role::User, vec![content_block]);
        self.request.messages.push(message);
        self
    }

    /// Add a tool use error result
    pub fn tool_error(mut self, tool_use_id: impl Into<String>, error: impl Into<String>) -> Self {
        let content_block = ContentBlock::tool_error(tool_use_id, error);
        let message = Message::new(Role::User, vec![content_block]);
        self.request.messages.push(message);
        self
    }

    /// Preset for code generation.
    ///
    /// It makes a Markdown code fence a stop sequence, so ask for bare code: a
    /// reply that opens with a fence ends there.
    pub fn code_generation(self) -> Self {
        ParameterBuilder::with_preset(self, PresetConfig::CODE_GENERATION)
            .stop_sequences(vec!["```".to_string()])
    }

    /// Enable adaptive thinking (recommended for current models)
    pub fn adaptive_thinking(mut self) -> Self {
        self.request.thinking = Some(ThinkingConfig::adaptive());
        self
    }

    /// Use Sonnet 5.5's thinking updates between tool calls, at low/medium/high effort.
    pub fn between_tools_thinking(mut self) -> Self {
        self.request.thinking = Some(ThinkingConfig::between_tools());
        self
    }

    /// Enable adaptive thinking with a summarized reasoning display
    pub fn adaptive_thinking_summarized(mut self) -> Self {
        self.request.thinking = Some(ThinkingConfig::adaptive_summarized());
        self
    }

    /// Set the output effort level
    pub fn effort(mut self, effort: OutputEffort) -> Self {
        let config = self
            .request
            .output_config
            .take()
            .unwrap_or_default()
            .with_effort(effort);
        self.request.output_config = Some(config);
        self
    }

    /// Enable fixed-budget extended thinking (legacy models only)
    pub fn thinking(mut self, budget_tokens: u32) -> Self {
        self.request.thinking = Some(ThinkingConfig::enabled(budget_tokens));
        self
    }

    /// Same as a plain thinking budget; tools need no separate setting.
    #[deprecated(note = "tools work with thinking as is; set a thinking budget")]
    pub fn thinking_with_tools(mut self, budget_tokens: u32) -> Self {
        self.request.thinking = Some(ThinkingConfig::enabled(budget_tokens));
        self
    }

    /// Preset for Opus with adaptive thinking at maximum effort.
    pub fn opus_deep_thinking(self) -> Self {
        self.model(crate::config::models::OPUS_4_8)
            .adaptive_thinking_summarized()
            .effort(OutputEffort::Max)
            .max_tokens(32000)
    }

    /// Preset for Sonnet with adaptive thinking at high effort.
    pub fn sonnet_balanced(self) -> Self {
        self.model(crate::config::models::SONNET_4_6)
            .adaptive_thinking()
            .effort(OutputEffort::High)
            .max_tokens(16000)
    }

    /// Preset for an agentic Opus configuration (adaptive thinking, xhigh effort).
    pub fn agentic(self) -> Self {
        self.model(crate::config::models::OPUS_4_8)
            .adaptive_thinking_summarized()
            .effort(OutputEffort::XHigh)
            .max_tokens(32000)
    }

    /// Build the message request
    ///
    /// Pending preset sampling values are applied only when the model is known to
    /// accept sampling parameters. The client leaves them out again under an API
    /// version that has none.
    pub fn build(self) -> MessageRequest {
        let mut request = self.request;
        if crate::config::models::is_known_to_accept_sampling(&request.model) {
            let preset = self.preset_sampling;
            request.temperature = request.temperature.or(preset.temperature);
            request.top_p = request.top_p.or(preset.top_p);
            request.preset_sampling = preset;
        }
        request
    }

    /// Build and validate the message request
    pub fn build_validated(self) -> Result<MessageRequest, crate::error::AnthropicError> {
        let request = self.build();

        // Use common validation utilities
        ValidationUtils::validate_messages_not_empty(request.messages.len(), "MessageRequest")?;
        ValidationUtils::validate_max_tokens(request.max_tokens, "MessageRequest")?;

        if let Some(temp) = request.temperature {
            ValidationUtils::validate_temperature(temp)?;
        }

        if let Some(top_p) = request.top_p {
            ValidationUtils::validate_top_p(top_p)?;
        }

        // Validate Claude 4 specific constraints
        ValidationUtils::validate_claude_4_constraints(
            &request.model,
            request.temperature,
            request.top_p,
        )?;

        // Validate thinking configuration
        if let Some(thinking) = &request.thinking {
            ValidationUtils::validate_thinking_config(&request.model, thinking.budget_tokens)?;
        }

        validate_model_options(&request)?;

        Ok(request)
    }

    /// Get a reference to the current request (for inspection)
    ///
    /// Preset sampling values are not included until [`MessageBuilder::build`]
    /// resolves them against the final model.
    pub fn as_request(&self) -> &MessageRequest {
        &self.request
    }
}

/// Validate documented restrictions for known model IDs, dated snapshots
/// included.
///
/// Unknown IDs pass through unchanged. Low-level HTTP calls remain available for
/// callers deliberately bypassing local validation as service capabilities evolve.
pub fn validate_model_options(
    request: &MessageRequest,
) -> Result<(), crate::error::AnthropicError> {
    use crate::config::models::{support, undated, Feature, Support, HAIKU_5_5};
    use crate::error::AnthropicError;
    // Current guides say to omit sampling parameters on these models: any
    // non-default value is a 400. Validated builds require omission instead
    // of second-guessing per-parameter defaults; unvalidated low-level calls
    // still send explicitly supplied values.
    let rejects = |feature| support(&request.model, feature) == Support::Unsupported;
    if rejects(Feature::SamplingParameters)
        && (request.temperature.is_some() || request.top_p.is_some() || request.top_k.is_some())
    {
        return Err(AnthropicError::invalid_input(
            "This model rejects non-default sampling parameters; omit temperature, top_p and top_k",
        ));
    }
    let rejects_forced_tools = rejects(Feature::ForcedToolChoice);
    if !rejects_forced_tools && undated(&request.model) != HAIKU_5_5 {
        return Ok(());
    }
    validate_current_model_prompt(request, rejects_forced_tools)?;
    validate_current_model_thinking(request)
}

fn validate_current_model_prompt(
    request: &MessageRequest,
    rejects_forced_tools: bool,
) -> Result<(), crate::error::AnthropicError> {
    use crate::error::AnthropicError;
    if rejects_forced_tools
        && request
            .tool_choice
            .as_ref()
            .is_some_and(|choice| matches!(choice.kind(), "any" | "tool"))
    {
        return Err(AnthropicError::invalid_input(
            "This model supports auto or none tool choice; forced tools are unsupported",
        ));
    }
    if ends_with_prefill(request) {
        return Err(AnthropicError::invalid_input(
            "This model does not accept assistant prefill",
        ));
    }
    Ok(())
}

/// Whether the request ends with the start of an answer. A last assistant message is
/// also how a paused turn is sent back: with a token, or ending with the block of a
/// server tool.
fn ends_with_prefill(request: &MessageRequest) -> bool {
    let has_token = request.fallback_credit_token.is_some()
        || matches!(
            request.resumption,
            Some(Resumption::Enabled { token: Some(_) })
        );
    !has_token
        && request.messages.last().is_some_and(|message| {
            message.role == Role::Assistant
                && matches!(
                    message.content.last(),
                    None | Some(ContentBlock::Text { .. })
                )
        })
}

fn validate_current_model_thinking(
    request: &MessageRequest,
) -> Result<(), crate::error::AnthropicError> {
    use crate::{
        config::models::{undated, HAIKU_5_5, SONNET_5_5},
        error::AnthropicError,
    };
    let model = undated(&request.model);
    let high_effort = request
        .output_config
        .as_ref()
        .and_then(|config| config.effort.as_ref())
        .is_some_and(|effort| matches!(effort, OutputEffort::XHigh | OutputEffort::Max));
    if let Some(thinking) = &request.thinking {
        let mode = thinking.thinking_type.as_str();
        let allowed = mode == "adaptive"
            || (model == SONNET_5_5 && mode == "between_tools")
            || (model == HAIKU_5_5 && mode == "disabled");
        if !allowed {
            return Err(AnthropicError::invalid_input(
                "This model requires adaptive thinking (Sonnet 5.5 also accepts between_tools; Haiku 5.5 also accepts disabled)",
            ));
        }
        if thinking.budget_tokens.is_some() || thinking.allow_tool_use.is_some() {
            return Err(AnthropicError::invalid_input(
                "Legacy thinking budgets and allow_tool_use are unsupported on this model",
            ));
        }
        if mode == "between_tools" {
            thinking.validate_between_tools()?;
            if high_effort {
                return Err(AnthropicError::invalid_input(
                    "between_tools requires low, medium or high effort",
                ));
            }
        }
        if mode == "disabled" && high_effort {
            return Err(AnthropicError::invalid_input(
                "Disabled thinking requires low, medium or high effort on this model",
            ));
        }
    }
    Ok(())
}

impl Default for MessageBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl From<MessageBuilder> for MessageRequest {
    fn from(builder: MessageBuilder) -> Self {
        builder.build()
    }
}

impl ValidatedBuilder<MessageRequest> for MessageBuilder {
    fn build_validated(self) -> Result<MessageRequest, crate::error::AnthropicError> {
        self.build_validated()
    }
}

impl FluentBuilder for MessageBuilder {
    fn inspect(&self) -> Option<&dyn std::fmt::Debug> {
        Some(self)
    }
}

impl ParameterBuilder for MessageBuilder {
    /// Apply a preset. Its `max_tokens` applies immediately; its sampling values
    /// are resolved against the final model when the request is built, so
    /// presets stay valid on models that reject sampling parameters.
    fn with_preset(mut self, preset: PresetConfig) -> Self {
        self.request.temperature = None;
        self.request.top_p = None;
        // Normalize like the explicit setters so deferred values match them.
        self.preset_sampling = PresetSampling {
            temperature: Some(preset.temperature.clamp(0.0, 1.0)),
            top_p: Some(preset.top_p.clamp(0.0, 1.0)),
        };
        self.max_tokens(preset.max_tokens)
    }

    fn temperature(self, temperature: f32) -> Self {
        self.temperature(temperature)
    }

    fn top_p(self, top_p: f32) -> Self {
        self.top_p(top_p)
    }

    fn max_tokens(self, max_tokens: u32) -> Self {
        self.max_tokens(max_tokens)
    }
}
