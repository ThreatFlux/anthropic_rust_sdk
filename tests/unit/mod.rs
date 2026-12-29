//! Unit tests for the Threatflux SDK
//!
//! These tests cover individual components and functions in isolation.
//! All tests use mocks and don't require external API access.

mod builders_test;
mod claude_4_test;
mod client_test;
mod config_test;
mod error_test;
mod managed_agents_requests_test;
mod managed_agents_test;
mod models_test;
mod session_stream_test;
mod streaming_test;
mod types_test;
mod utils_test;

/// Process-wide lock serializing tests that read or mutate the shared
/// `ANTHROPIC_*` environment variables. Environment variables are global to the
/// process, so without this guard parallel `from_env`-style tests race each
/// other (one test's `set_var`/`remove_var` clobbers another mid-flight).
/// Submodules acquire it via `super::env_guard()` before touching env state.
pub static ENV_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Acquire the shared env lock, recovering from a poisoned mutex (a panicking
/// test should not wedge every other env test).
pub fn env_guard() -> std::sync::MutexGuard<'static, ()> {
    ENV_MUTEX.lock().unwrap_or_else(|p| p.into_inner())
}

#[cfg(test)]
mod legacy_config_tests {
    use std::time::Duration;
    use threatflux_anthropic_sdk::{error::AnthropicError, Config};

    #[test]
    fn test_config_creation() {
        let config = Config::new("test-key").unwrap();
        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.timeout, Duration::from_secs(600));
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_config_empty_key() {
        let result = Config::new("");
        assert!(matches!(result, Err(AnthropicError::Config(_))));
    }

    #[test]
    fn test_config_builder_pattern() {
        let config = Config::new("test-key")
            .unwrap()
            .with_timeout(Duration::from_secs(30))
            .with_max_retries(5)
            .with_default_model("claude-3-sonnet-20240229");

        assert_eq!(config.timeout, Duration::from_secs(30));
        assert_eq!(config.max_retries, 5);
        assert_eq!(config.default_model, "claude-3-sonnet-20240229");
    }

    #[test]
    fn test_config_validation() {
        let config = Config::new("valid-key").unwrap();
        assert!(config.validate().is_ok());

        let mut invalid_config = config.clone();
        invalid_config.api_key = String::new();
        assert!(invalid_config.validate().is_err());
    }
}

#[cfg(test)]
mod legacy_message_builder_tests {
    use threatflux_anthropic_sdk::builders::MessageBuilder;
    use threatflux_anthropic_sdk::models::common::Role;

    #[test]
    fn test_message_builder_basic() {
        let request = MessageBuilder::new()
            .model("claude-3-5-haiku-20241022")
            .max_tokens(100)
            .user("Hello")
            .build();

        assert_eq!(request.model, "claude-3-5-haiku-20241022");
        assert_eq!(request.max_tokens, 100);
        assert_eq!(request.messages.len(), 1);
        assert_eq!(request.messages[0].role, Role::User);
    }

    #[test]
    fn test_message_builder_conversation() {
        let request = MessageBuilder::new()
            .conversation(&[
                (Role::User, "Hello"),
                (Role::Assistant, "Hi there!"),
                (Role::User, "How are you?"),
            ])
            .build();

        assert_eq!(request.messages.len(), 3);
        assert_eq!(request.messages[0].role, Role::User);
        assert_eq!(request.messages[1].role, Role::Assistant);
        assert_eq!(request.messages[2].role, Role::User);
    }

    #[test]
    fn test_message_builder_presets() {
        let creative = MessageBuilder::new().temperature(0.9).build();
        assert!(creative.temperature.unwrap() > 0.8);

        let analytical = MessageBuilder::new().temperature(0.3).build();
        assert!(analytical.temperature.unwrap() < 0.4);

        // Presets send sampling values only to models that accept them.
        let code = MessageBuilder::new()
            .model("claude-sonnet-4-6")
            .code_generation()
            .build();
        assert!(code.temperature.unwrap() < 0.2);
        assert!(code.stop_sequences.is_some());

        // The default model (Claude Haiku 5.5) rejects sampling parameters, so
        // the preset keeps its stop sequences and max_tokens but omits them.
        let code = MessageBuilder::new().code_generation().build();
        assert_eq!(code.model, "claude-haiku-5-5");
        assert_eq!(code.temperature, None);
        assert_eq!(code.top_p, None);
        assert!(code.stop_sequences.is_some());
    }

    #[test]
    fn test_message_builder_validation() {
        // Valid request
        let valid = MessageBuilder::new().user("Hello").build_validated();
        assert!(valid.is_ok());

        // Invalid - no messages
        let invalid = MessageBuilder::new().build_validated();
        assert!(invalid.is_err());

        // Invalid - zero max_tokens
        let invalid = MessageBuilder::new()
            .max_tokens(0)
            .user("Hello")
            .build_validated();
        assert!(invalid.is_err());

        // Out-of-range temperature is clamped into [0.0, 1.0] by the builder, so
        // the request validates successfully with the clamped value (1.0) rather
        // than erroring.
        let clamped = MessageBuilder::new()
            .model("claude-sonnet-4-6")
            .temperature(1.5)
            .user("Hello")
            .build_validated();
        assert!(clamped.is_ok());
        assert_eq!(clamped.unwrap().temperature, Some(1.0));

        // The default model rejects explicit sampling parameters.
        let rejected = MessageBuilder::new()
            .temperature(0.5)
            .user("Hello")
            .build_validated();
        assert!(rejected.is_err());
    }
}

#[cfg(test)]
mod legacy_batch_builder_tests {
    use threatflux_anthropic_sdk::builders::BatchBuilder;

    #[test]
    fn test_batch_builder_basic() {
        let batch = BatchBuilder::new()
            .add_simple_request("test1", "claude-3-5-haiku-20241022", "Hello", 100)
            .add_simple_request("test2", "claude-3-5-haiku-20241022", "World", 100)
            .build();

        assert_eq!(batch.requests.len(), 2);
        assert_eq!(batch.requests[0].custom_id, "test1");
        assert_eq!(batch.requests[1].custom_id, "test2");
    }

    #[test]
    fn test_batch_builder_validation() {
        // Valid batch
        let valid = BatchBuilder::new()
            .add_simple_request("test", "claude-3-5-haiku-20241022", "Hello", 100)
            .build_validated();
        assert!(valid.is_ok());

        // Invalid - empty batch
        let invalid = BatchBuilder::new().build_validated();
        assert!(invalid.is_err());

        // Invalid - duplicate custom IDs
        let invalid = BatchBuilder::new()
            .add_simple_request("same", "claude-3-5-haiku-20241022", "Hello", 100)
            .add_simple_request("same", "claude-3-5-haiku-20241022", "World", 100)
            .build_validated();
        assert!(invalid.is_err());
    }

    #[test]
    fn test_batch_builder_with_defaults() {
        let batch = BatchBuilder::new()
            .with_defaults("claude-3-5-haiku-20241022", 200)
            .add("test1", "Hello")
            .add("test2", "World")
            .build();

        assert_eq!(batch.requests.len(), 2);
        assert_eq!(batch.requests[0].params.model, "claude-3-5-haiku-20241022");
        assert_eq!(batch.requests[0].params.max_tokens, 200);
    }
}

#[cfg(test)]
mod legacy_error_tests {
    use threatflux_anthropic_sdk::error::AnthropicError;

    #[test]
    fn test_error_types() {
        let config_error = AnthropicError::config("test error");
        assert!(matches!(config_error, AnthropicError::Config(_)));

        let auth_error = AnthropicError::auth("unauthorized");
        assert!(matches!(auth_error, AnthropicError::Auth(_)));

        let api_error = AnthropicError::api_error(404, "not found".to_string(), None);
        assert!(matches!(api_error, AnthropicError::Api { .. }));
    }

    #[test]
    fn test_error_retryable() {
        let retryable = AnthropicError::api_error(500, "server error".to_string(), None);
        assert!(retryable.is_retryable());

        let not_retryable = AnthropicError::api_error(400, "bad request".to_string(), None);
        assert!(!not_retryable.is_retryable());

        let rate_limit = AnthropicError::rate_limit("too many requests");
        assert!(rate_limit.is_retryable());
    }

    #[test]
    fn test_status_code() {
        let api_error = AnthropicError::api_error(404, "not found".to_string(), None);
        assert_eq!(api_error.status_code(), Some(404));

        let config_error = AnthropicError::config("test");
        assert_eq!(config_error.status_code(), None);
    }
}

#[cfg(test)]
mod legacy_model_tests {
    use jiff::Timestamp;
    use threatflux_anthropic_sdk::models::{
        common::{ContentBlock, Role, Usage},
        message::Message,
        model::{Model, ModelFamily, ModelSize},
    };

    #[test]
    fn test_content_block_creation() {
        let text_block = ContentBlock::text("Hello world");
        assert_eq!(text_block.as_text(), Some("Hello world"));

        let tool_use = ContentBlock::tool_use("test", "calculator", serde_json::json!({"x": 5}));
        if let ContentBlock::ToolUse { name, .. } = tool_use {
            assert_eq!(name, "calculator");
        } else {
            panic!("Expected ToolUse variant");
        }
    }

    #[test]
    fn test_message_creation() {
        let message = Message::user("Hello");
        assert_eq!(message.role, Role::User);
        assert_eq!(message.text(), "Hello");

        let message = Message::assistant("Hi there!");
        assert_eq!(message.role, Role::Assistant);
        assert_eq!(message.text(), "Hi there!");
    }

    #[test]
    fn test_usage_calculation() {
        let usage = Usage::new(100, 50);
        assert_eq!(usage.total_tokens(), 150);
        assert_eq!(usage.input_tokens, 100);
        assert_eq!(usage.output_tokens, 50);
    }

    #[test]
    fn test_model_family_parsing() {
        assert!(matches!(
            "claude-3-5-haiku-20241022".parse::<ModelFamily>(),
            Ok(ModelFamily::Claude35)
        ));
        assert!(matches!(
            "claude-3-opus-20240229".parse::<ModelFamily>(),
            Ok(ModelFamily::Claude3)
        ));
        assert!(matches!(
            "claude-2.1".parse::<ModelFamily>(),
            Ok(ModelFamily::Legacy)
        ));
    }

    #[test]
    fn test_model_size_parsing() {
        assert!(matches!(
            "claude-3-5-haiku-20241022".parse::<ModelSize>(),
            Ok(ModelSize::Haiku)
        ));
        assert!(matches!(
            "claude-3-sonnet-20240229".parse::<ModelSize>(),
            Ok(ModelSize::Sonnet)
        ));
        assert!(matches!(
            "claude-3-opus-20240229".parse::<ModelSize>(),
            Ok(ModelSize::Opus)
        ));
    }

    #[test]
    fn test_model_capabilities() {
        let model = Model {
            id: "claude-3-5-haiku-20241022".to_string(),
            object_type: "model".to_string(),
            display_name: "Claude 3.5 Haiku".to_string(),
            description: None,
            max_input_tokens: None,
            max_tokens: Some(200000),
            max_output_tokens: Some(8192),
            input_cost_per_token: Some(0.00025),
            output_cost_per_token: Some(0.00125),
            capabilities: Some(vec!["vision".to_string(), "tool_use".to_string()].into()),
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
            lifecycle: None,
            deprecated_at: None,
            retires_at: None,
            line: None,
            deprecated: Some(false),
            deprecation_date: None,
        };

        assert!(model.supports_vision());
        assert!(model.supports_tools());
        assert!(!model.is_deprecated());
        assert_eq!(model.family(), ModelFamily::Claude35);
        assert_eq!(model.size(), ModelSize::Haiku);
    }
}

#[cfg(test)]
mod legacy_pagination_tests {
    use threatflux_anthropic_sdk::types::Pagination;

    #[test]
    fn test_pagination_builder() {
        let pagination = Pagination::new()
            .with_limit(50)
            .with_after("cursor_123")
            .with_before("cursor_456");

        assert_eq!(pagination.limit, Some(50));
        assert_eq!(pagination.after, Some("cursor_123".to_string()));
        assert_eq!(pagination.before, Some("cursor_456".to_string()));
    }

    #[test]
    fn test_pagination_default() {
        let pagination = Pagination::default();
        assert_eq!(pagination.limit, Some(20));
        assert!(pagination.after.is_none());
        assert!(pagination.before.is_none());
    }
}
