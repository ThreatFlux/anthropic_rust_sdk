//! Messages API implementation

use crate::{
    client::Client,
    config::ApiVersion,
    error::{AnthropicError, Result},
    models::{
        common::{ContentBlock, Role},
        message::{
            Message, MessageRequest, MessageResponse, PresetSampling, TokenCountRequest,
            TokenCountResponse,
        },
    },
    streaming::message_stream::MessageStream,
    types::{HttpMethod, RequestOptions},
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Validate known request content while preserving explicitly supplied future blocks.
fn validate_content(messages: &[Message]) -> Result<()> {
    for message in messages {
        for block in &message.content {
            block.checked_replay(
                &message.role,
                crate::models::common::ReplayUnknownPolicy::Preserve,
            )?;
        }
    }
    Ok(())
}

/// Reject content that API version `2026-10-21` answers with a 400.
fn validate_version_content(messages: &[Message]) -> Result<()> {
    for message in messages {
        for block in &message.content {
            let problem = match (block, &message.role) {
                (ContentBlock::Document { .. }, Role::Assistant) => {
                    "document blocks directly in assistant messages"
                }
                (
                    ContentBlock::Text {
                        citations: Some(citations),
                        ..
                    },
                    Role::User,
                ) if !citations.is_empty() => "citations on text blocks in user messages",
                _ => continue,
            };
            return Err(AnthropicError::invalid_input(format!(
                "API version 2026-10-21 does not accept {problem}"
            )));
        }
    }
    Ok(())
}

/// Refuse extra parameters that have a field of their own.
///
/// They would overwrite the field in the request body after it was checked.
/// `extra_of` gives the extras of a request, which tell a name that has a field
/// from one that has none.
fn reject_modeled_extras<T: DeserializeOwned>(
    extra: &HashMap<String, Value>,
    extra_of: fn(&T) -> &HashMap<String, Value>,
) -> Result<()> {
    for name in extra.keys() {
        let mut probe = json!({"model": "", "max_tokens": 0, "messages": []});
        probe[name] = Value::Null;
        // `user_profile_id` is a field that goes out as a header.
        let unknown = name != "user_profile_id"
            && serde_json::from_value::<T>(probe)
                .is_ok_and(|request| extra_of(&request).contains_key(name));
        if !unknown {
            return Err(AnthropicError::invalid_input(format!(
                "`{name}` has a field on the request; set that instead of an extra parameter"
            )));
        }
    }
    Ok(())
}

/// Bring a message request into the form the selected API version accepts.
///
/// Shared by Messages and Message Batches.
pub(crate) fn resolve_request(request: &mut MessageRequest, version: &ApiVersion) -> Result<()> {
    reject_modeled_extras(&request.extra, |request: &MessageRequest| &request.extra)?;
    validate_content(&request.messages)?;
    request.resolve_output_format()?;
    if *version == ApiVersion::V2023_06_01 {
        (request.temperature, request.top_p) = request.sampling_with_preset();
    }
    // Only this SDK reads it.
    request.preset_sampling = PresetSampling::default();
    if *version != ApiVersion::V2026_10_21 {
        return Ok(());
    }
    let sampling = [
        ("temperature", request.temperature.is_some()),
        ("top_p", request.top_p.is_some()),
        ("top_k", request.top_k.is_some()),
    ];
    if let Some((name, _)) = sampling.iter().find(|(_, set)| *set) {
        return Err(AnthropicError::invalid_input(format!(
            "API version 2026-10-21 has no {name} parameter; leave it out or use 2023-06-01"
        )));
    }
    validate_version_content(&request.messages)
}

/// API client for Messages endpoints
#[derive(Clone)]
pub struct MessagesApi {
    client: Client,
}

impl MessagesApi {
    /// Create a new Messages API client
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Serialize a message request and move the profile attribution into the
    /// header required by Anthropic's Messages API.
    fn prepare_request(
        &self,
        mut request: MessageRequest,
        options: Option<RequestOptions>,
    ) -> Result<(Value, Option<RequestOptions>)> {
        resolve_request(&mut request, &self.client.api_version(options.as_ref())?)?;
        let user_profile_id = request.user_profile_id.take();
        let mut options = options.unwrap_or_default();
        if let Some(user_profile_id) = user_profile_id {
            options.set_header("anthropic-user-profile-id", user_profile_id);
        }
        Ok((serde_json::to_value(request)?, Some(options)))
    }

    fn prepare_token_count_request(
        &self,
        mut request: TokenCountRequest,
        options: Option<RequestOptions>,
    ) -> Result<(Value, Option<RequestOptions>)> {
        reject_modeled_extras(&request.extra, |request: &TokenCountRequest| &request.extra)?;
        validate_content(&request.messages)?;
        if self.client.api_version(options.as_ref())? == ApiVersion::V2026_10_21 {
            validate_version_content(&request.messages)?;
        }
        let user_profile_id = request.user_profile_id.take();
        let mut options = options.unwrap_or_default();
        if let Some(user_profile_id) = user_profile_id {
            options.set_header("anthropic-user-profile-id", user_profile_id);
        }
        Ok((serde_json::to_value(request)?, Some(options)))
    }

    /// Create a message
    ///
    /// The response comes as a whole, even if the request has `stream` set. For
    /// a stream, use [`MessagesApi::create_stream`].
    ///
    /// # Example
    /// ```rust,no_run
    /// use threatflux_anthropic_sdk::{Client, Config, models::message::MessageRequest};
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::from_env()?;
    /// let request = MessageRequest::new()
    ///     .model("claude-haiku-4-5")
    ///     .max_tokens(1000)
    ///     .add_user_message("Hello, Claude!");
    ///
    /// let response = client.messages().create(request, None).await?;
    /// println!("Response: {:?}", response);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create(
        &self,
        mut request: MessageRequest,
        options: Option<RequestOptions>,
    ) -> Result<MessageResponse> {
        // This call reads one JSON response, which a stream is not.
        request.stream = None;
        let (body, options) = self.prepare_request(request, options)?;
        self.client
            .request(HttpMethod::Post, "/messages", Some(body), options)
            .await
    }

    /// Create a streaming message
    ///
    /// # Example
    /// ```rust,no_run
    /// use threatflux_anthropic_sdk::{Client, Config, models::message::MessageRequest};
    /// use futures::StreamExt;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::from_env()?;
    /// let request = MessageRequest::new()
    ///     .model("claude-haiku-4-5")
    ///     .max_tokens(1000)
    ///     .add_user_message("Hello, Claude!")
    ///     .stream(true);
    ///
    /// let mut stream = client.messages().create_stream(request, None).await?;
    /// while let Some(event) = stream.next().await {
    ///     match event {
    ///         Ok(event) => println!("Event: {:?}", event),
    ///         Err(e) => eprintln!("Error: {}", e),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create_stream(
        &self,
        request: MessageRequest,
        options: Option<RequestOptions>,
    ) -> Result<MessageStream> {
        self.create_stream_with_limits(request, crate::streaming::StreamLimits::default(), options)
            .await
    }

    /// Create a message stream with explicit frame, tool-input, block and queue limits.
    /// Dropping the returned stream cancels its HTTP producer.
    pub async fn create_stream_with_limits(
        &self,
        mut request: MessageRequest,
        limits: crate::streaming::StreamLimits,
        options: Option<RequestOptions>,
    ) -> Result<MessageStream> {
        limits.validate()?;
        // Ensure streaming is enabled
        request.stream = Some(true);

        let (body, options) = self.prepare_request(request, options)?;
        let response = self
            .client
            .request_stream(HttpMethod::Post, "/messages", Some(body), options)
            .await?;

        MessageStream::new_with_limits(response, limits).await
    }

    /// Count tokens in a message
    ///
    /// # Example
    /// ```rust,no_run
    /// use threatflux_anthropic_sdk::{Client, Config, models::message::TokenCountRequest};
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::from_env()?;
    /// let request = TokenCountRequest::new()
    ///     .model("claude-haiku-4-5")
    ///     .add_user_message("Hello, Claude!");
    ///
    /// let response = client.messages().count_tokens(request, None).await?;
    /// println!("Token count: {}", response.input_tokens);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn count_tokens(
        &self,
        request: TokenCountRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenCountResponse> {
        let (body, options) = self.prepare_token_count_request(request, options)?;
        self.client
            .request(
                HttpMethod::Post,
                "/messages/count_tokens",
                Some(body),
                options,
            )
            .await
    }

    /// Count tokens for a simple text message (convenience method)
    pub async fn count_tokens_simple(
        &self,
        model: &str,
        text: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenCountResponse> {
        let request = TokenCountRequest::new().model(model).add_user_message(text);

        self.count_tokens(request, options).await
    }
}
