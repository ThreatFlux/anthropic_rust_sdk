//! Configuration for the Anthropic API client

use crate::error::{AnthropicError, Result};
use crate::models::macros::open_string_enum;
use reqwest::header::HeaderValue;
use std::time::Duration;
use url::Url;

open_string_enum! {
    /// A version of the API, sent as `anthropic-version`.
    #[derive(Default)]
    pub enum ApiVersion {
        /// The version before `2026-10-21`. Sampling parameters need it
        V2023_06_01 = "2023-06-01",
        /// The latest stable version, and this SDK's default. It removes
        /// `temperature`, `top_p` and `top_k`, and renames some administration
        /// fields. See the
        /// [migration guide](https://platform.claude.com/docs/en/api/migration-2026-10-21).
        #[default]
        V2026_10_21 = "2026-10-21",
    }
}

/// Default model to use when none is specified: Claude Haiku 5.5.
///
/// The fastest, lowest-cost current model (1M context, 128K output, adaptive
/// thinking on by default, default effort `medium`). Pipelines that need more
/// capability should raise the model explicitly per request with
/// [`crate::models::message::MessageRequest::model`] — e.g.
/// [`models::SONNET_5_6`], [`models::OPUS_5_6`] or [`models::FABLE_5_2`].
///
/// Claude Haiku 5.5 rejects non-default `temperature`, `top_p` and `top_k`
/// values; see [`models::supports_sampling_parameters`].
pub const DEFAULT_MODEL: &str = models::HAIKU_5_5;

/// Default request timeout: 10 minutes, the longest the API recommends for a
/// request that is not streamed.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

/// Available Claude models.
///
/// Model ids are passed as plain strings, so any id can be used; these constants
/// track the current catalog. Retired ids are kept (deprecated) for source
/// compatibility but will return `404` from the API.
pub mod models {
    // --- Current models ---------------------------------------------------

    /// Claude Haiku 5.5 — the crate default. 1M context, 128K output; adaptive
    /// thinking on by default; rejects non-default sampling parameters.
    pub const HAIKU_5_5: &str = "claude-haiku-5-5";
    /// Claude Opus 5.6 (released 2026-12-21). Adaptive thinking is always on,
    /// default effort `medium`; rejects sampling parameters, forced tool choice
    /// and assistant prefill. Needs 30-day data retention unless your
    /// organization is eligible to use it without.
    pub const OPUS_5_6: &str = "claude-opus-5-6";
    /// Claude Sonnet 5.6 (released 2026-12-21). Same request rules as
    /// [`OPUS_5_6`]; `between_tools` thinking is no longer accepted.
    pub const SONNET_5_6: &str = "claude-sonnet-5-6";
    /// Claude Fable 5.2. Adaptive thinking is always enabled; requires 30-day
    /// data retention.
    pub const FABLE_5_2: &str = "claude-fable-5-2";
    /// Claude Mythos 5.2. Access is gated by Anthropic's verification programs.
    pub const MYTHOS_5_2: &str = "claude-mythos-5-2";
    /// Claude Opus 5.5. Adaptive thinking is always enabled.
    pub const OPUS_5_5: &str = "claude-opus-5-5";
    /// Claude Sonnet 5.5. Supports adaptive and between-tools thinking.
    pub const SONNET_5_5: &str = "claude-sonnet-5-5";
    /// Claude Fable 5.1. Availability depends on account eligibility.
    pub const FABLE_5_1: &str = "claude-fable-5-1";
    /// Claude Mythos 5.1. Access is gated by Anthropic.
    pub const MYTHOS_5_1: &str = "claude-mythos-5-1";

    /// Documented support for a model feature. An unrecognized ID is unknown.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum Support {
        /// The model supports this feature.
        Supported,
        /// The model explicitly does not support this feature.
        Unsupported,
        /// This SDK has no authoritative capability information.
        Unknown,
    }

    /// Features exposed by the dated local model catalog.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum Feature {
        /// Thinking of any supported kind.
        Thinking,
        /// Adaptive thinking.
        AdaptiveThinking,
        /// Output effort controls.
        Effort,
        /// Extra-high effort.
        XHighEffort,
        /// A million-token context window.
        Context1M,
        /// Forced `any` or named `tool` selection, independent of thinking settings.
        ForcedToolChoice,
        /// Non-default `temperature`, `top_p` or `top_k` values.
        SamplingParameters,
    }

    /// Query documented capabilities without treating unknown models as unsupported.
    ///
    /// Verified 2026-12-29 against the official model overview, the model
    /// deprecations page and the Claude Opus 5.6 and Claude Sonnet 5.6 migration
    /// guides (older entries verified 2026-10-03 and 2026-11-12). The Models
    /// API does not report forced-tool-choice support. This catalog never restricts
    /// the string IDs accepted by the HTTP APIs.
    ///
    /// A dated snapshot ID such as `claude-haiku-4-5-20251001` is looked up
    /// under its undated name.
    pub fn support(model: &str, feature: Feature) -> Support {
        let model = undated(model);
        if !all_models().contains(&model) {
            return Support::Unknown;
        }
        if feature == Feature::ForcedToolChoice {
            return match model {
                OPUS_5_6 | SONNET_5_6 | OPUS_5_5 | SONNET_5_5 | FABLE_5_2 | MYTHOS_5_2
                | FABLE_5_1 | MYTHOS_5_1 => Support::Unsupported,
                HAIKU_5_5 | OPUS_5 => Support::Supported,
                _ => Support::Unknown,
            };
        }
        let supported = match feature {
            Feature::Thinking => supports_thinking(model),
            Feature::AdaptiveThinking => supports_adaptive_thinking(model),
            Feature::Effort => supports_effort(model),
            Feature::XHighEffort => supports_xhigh_effort(model),
            Feature::Context1M => supports_1m_context(model),
            Feature::SamplingParameters => supports_sampling_parameters(model),
            Feature::ForcedToolChoice => unreachable!(),
        };
        if supported {
            Support::Supported
        } else {
            Support::Unsupported
        }
    }

    /// Whether a model is known to accept sampling parameters.
    ///
    /// Retired models count, since other platforms and gateways may still serve
    /// them. An ID that is not known at all is most likely a newer model, and
    /// those reject sampling values.
    pub(crate) fn is_known_to_accept_sampling(model: &str) -> bool {
        const RETIRED: [&str; 5] = [
            "claude-3-",
            "claude-opus-4-1",
            "claude-opus-4-20250514",
            "claude-sonnet-4-5",
            "claude-sonnet-4-20250514",
        ];
        support(model, Feature::SamplingParameters) == Support::Supported
            || RETIRED.iter().any(|prefix| model.starts_with(prefix))
    }

    /// Claude Fable 5 — most capable widely released model. Always-on thinking;
    /// requires 30-day data retention.
    pub const FABLE_5: &str = "claude-fable-5";
    /// Claude Mythos 5 — same capabilities as Fable 5 (Project Glasswing only).
    pub const MYTHOS_5: &str = "claude-mythos-5";
    /// Claude Opus 5 — current frontier model.
    pub const OPUS_5: &str = "claude-opus-5";
    /// Claude Sonnet 5 — current balanced model.
    pub const SONNET_5: &str = "claude-sonnet-5";
    /// Claude Opus 4.8 — most capable Opus-tier model.
    pub const OPUS_4_8: &str = "claude-opus-4-8";
    /// Claude Opus 4.7 — previous-generation Opus.
    pub const OPUS_4_7: &str = "claude-opus-4-7";
    /// Claude Opus 4.6.
    pub const OPUS_4_6: &str = "claude-opus-4-6";
    /// Claude Sonnet 4.6 — best balance of speed and intelligence.
    pub const SONNET_4_6: &str = "claude-sonnet-4-6";
    /// Claude Haiku 4.5 — fastest, most cost-effective.
    pub const HAIKU_4_5: &str = "claude-haiku-4-5";

    // --- Deprecated (still served) ---------------------------------------

    /// Claude Opus 4.5. Deprecated 2026-11-23; **retires 2027-01-22**, after
    /// which requests return `404`.
    #[deprecated(note = "retires on 2027-01-22; use OPUS_5_6 or OPUS_5_5")]
    pub const OPUS_4_5: &str = "claude-opus-4-5";

    // --- Retired (return 404; kept for source compatibility) -------------

    /// Retired on 2026-11-30 — use [`SONNET_5_6`].
    #[deprecated(note = "retired by Anthropic on 2026-11-30; use SONNET_5_6")]
    pub const SONNET_4_5: &str = "claude-sonnet-4-5";
    /// Retired on 2026-08-05 — use [`OPUS_4_8`].
    #[deprecated(note = "retired by Anthropic on 2026-08-05; use OPUS_4_8")]
    pub const OPUS_4_1: &str = "claude-opus-4-1";
    /// Retired — use [`OPUS_4_8`].
    #[deprecated(note = "retired by Anthropic; use OPUS_4_8")]
    pub const OPUS_4: &str = "claude-opus-4-20250514";
    /// Retired — use [`SONNET_4_6`].
    #[deprecated(note = "retired by Anthropic; use SONNET_4_6")]
    pub const SONNET_4: &str = "claude-sonnet-4-20250514";
    /// Retired — use [`SONNET_4_6`].
    #[deprecated(note = "retired by Anthropic; use SONNET_4_6")]
    pub const SONNET_3_7: &str = "claude-3-7-sonnet-20250219";
    /// Retired — use [`HAIKU_4_5`].
    #[deprecated(note = "retired by Anthropic; use HAIKU_4_5")]
    pub const HAIKU_3_5: &str = "claude-3-5-haiku-20241022";
    /// Retired — use [`SONNET_4_6`].
    #[deprecated(note = "retired by Anthropic; use SONNET_4_6")]
    pub const SONNET_3_5: &str = "claude-3-5-sonnet-20241022";
    /// Retired — use [`OPUS_4_8`].
    #[deprecated(note = "retired by Anthropic; use OPUS_4_8")]
    pub const OPUS_3: &str = "claude-3-opus-20240229";

    /// Models that support thinking (adaptive and/or extended).
    #[allow(deprecated)]
    pub fn supports_thinking(model: &str) -> bool {
        supports_adaptive_thinking(model) || matches!(undated(model), OPUS_4_5 | HAIKU_4_5)
    }

    /// Models that support adaptive thinking (`thinking: {type: "adaptive"}`).
    pub fn supports_adaptive_thinking(model: &str) -> bool {
        matches!(
            undated(model),
            HAIKU_5_5
                | OPUS_5_6
                | SONNET_5_6
                | FABLE_5_2
                | MYTHOS_5_2
                | OPUS_5_5
                | SONNET_5_5
                | FABLE_5_1
                | MYTHOS_5_1
                | FABLE_5
                | MYTHOS_5
                | OPUS_5
                | SONNET_5
                | OPUS_4_8
                | OPUS_4_7
                | OPUS_4_6
                | SONNET_4_6
        )
    }

    /// Models that support the `effort` output parameter.
    #[allow(deprecated)]
    pub fn supports_effort(model: &str) -> bool {
        matches!(
            undated(model),
            HAIKU_5_5
                | OPUS_5_6
                | SONNET_5_6
                | FABLE_5_2
                | MYTHOS_5_2
                | OPUS_5_5
                | SONNET_5_5
                | FABLE_5_1
                | MYTHOS_5_1
                | FABLE_5
                | MYTHOS_5
                | OPUS_5
                | SONNET_5
                | OPUS_4_8
                | OPUS_4_7
                | OPUS_4_6
                | OPUS_4_5
                | SONNET_4_6
        )
    }

    /// Models that support the `xhigh` effort level.
    pub fn supports_xhigh_effort(model: &str) -> bool {
        matches!(
            undated(model),
            HAIKU_5_5
                | OPUS_5_6
                | SONNET_5_6
                | FABLE_5_2
                | MYTHOS_5_2
                | OPUS_5_5
                | SONNET_5_5
                | FABLE_5_1
                | MYTHOS_5_1
                | FABLE_5
                | MYTHOS_5
                | OPUS_5
                | OPUS_4_8
                | OPUS_4_7
        )
    }

    /// Check if a model supports a 1M-token context window.
    pub fn supports_1m_context(model: &str) -> bool {
        matches!(
            undated(model),
            HAIKU_5_5
                | OPUS_5_6
                | SONNET_5_6
                | FABLE_5_2
                | MYTHOS_5_2
                | OPUS_5_5
                | SONNET_5_5
                | FABLE_5_1
                | MYTHOS_5_1
                | FABLE_5
                | MYTHOS_5
                | OPUS_5
                | SONNET_5
                | OPUS_4_8
                | OPUS_4_7
                | OPUS_4_6
                | SONNET_4_6
        )
    }

    /// Always `None`: this catalog has no limits for thinking budgets.
    ///
    /// Models that take `budget_tokens` accept any value from 1024 to below
    /// `max_tokens`. For the others, see [`supports_adaptive_thinking`] and the
    /// `effort` parameter.
    pub fn max_thinking_tokens(_model: &str) -> Option<u32> {
        None
    }

    /// Models that accept non-default `temperature`, `top_p` and `top_k` values.
    ///
    /// Returns `false` for catalog models that reject non-default sampling values
    /// with a 400 on every request (Claude Haiku 5.5, Sonnet 5.6/5.5/5, Opus
    /// 5.6/5.5/5/4.8/4.7 and every Fable/Mythos model), and `true` for older
    /// catalog models and for IDs this catalog does not know, so new or custom IDs
    /// are never restricted locally.
    ///
    /// Builder presets are stricter: they send sampling values only to models that
    /// are known to accept them, retired ones included, because every model
    /// released since Claude Opus 4.7 rejects them. API version `2026-10-21`, the
    /// default, rejects them for all models.
    pub fn supports_sampling_parameters(model: &str) -> bool {
        !matches!(
            undated(model),
            HAIKU_5_5
                | OPUS_5_6
                | SONNET_5_6
                | FABLE_5_2
                | MYTHOS_5_2
                | OPUS_5_5
                | SONNET_5_5
                | FABLE_5_1
                | MYTHOS_5_1
                | FABLE_5
                | MYTHOS_5
                | OPUS_5
                | SONNET_5
                | OPUS_4_8
                | OPUS_4_7
        )
    }

    /// Documented context window (input tokens) for a catalog model.
    ///
    /// `None` for IDs this catalog does not know; query the Models API
    /// (`max_input_tokens`) for authoritative live values.
    pub fn context_window(model: &str) -> Option<u32> {
        if supports_1m_context(model) {
            Some(1_000_000)
        } else if is_valid_model(model) {
            Some(200_000)
        } else {
            None
        }
    }

    /// Documented synchronous Messages API output ceiling (`max_tokens`) for a
    /// catalog model.
    ///
    /// `None` for IDs this catalog does not know; query the Models API
    /// (`max_tokens`) for authoritative live values.
    #[allow(deprecated)]
    pub fn max_output_tokens(model: &str) -> Option<u32> {
        match undated(model) {
            HAIKU_4_5 | OPUS_4_5 => Some(64_000),
            _ if is_valid_model(model) => Some(128_000),
            _ => None,
        }
    }

    /// Get all models that Anthropic still serves, as of 2026-12-29.
    ///
    /// Includes [`OPUS_4_5`], which is deprecated and retires on 2027-01-22. Use
    /// the Models API for the live list: each model there has a
    /// [`lifecycle`](crate::models::Model::lifecycle).
    #[allow(deprecated)]
    pub fn all_models() -> &'static [&'static str] {
        &[
            HAIKU_5_5, OPUS_5_6, SONNET_5_6, FABLE_5_2, MYTHOS_5_2, OPUS_5_5, SONNET_5_5,
            FABLE_5_1, MYTHOS_5_1, FABLE_5, MYTHOS_5, OPUS_5, SONNET_5, OPUS_4_8, OPUS_4_7,
            OPUS_4_6, SONNET_4_6, HAIKU_4_5, OPUS_4_5,
        ]
    }

    /// The date Anthropic retired a catalog model, or has announced it will.
    ///
    /// `None` for active models, whose published dates are only "not sooner
    /// than", and for IDs this catalog does not know. Verified 2026-12-29
    /// against the [model deprecations page](https://platform.claude.com/docs/en/about-claude/model-deprecations).
    /// The dates cover the Claude API; cloud platforms can differ.
    #[allow(deprecated)]
    pub fn retirement_date(model: &str) -> Option<jiff::civil::Date> {
        use jiff::civil::date;
        match model {
            HAIKU_3_5 | SONNET_3_7 => return Some(date(2026, 2, 19)),
            SONNET_3_5 => return Some(date(2025, 10, 28)),
            OPUS_3 => return Some(date(2026, 1, 5)),
            OPUS_4 | SONNET_4 => return Some(date(2026, 6, 15)),
            _ => {}
        }
        match undated(model) {
            OPUS_4_5 => Some(date(2027, 1, 22)),
            SONNET_4_5 => Some(date(2026, 11, 30)),
            OPUS_4_1 => Some(date(2026, 8, 5)),
            _ => None,
        }
    }

    /// Drop a trailing `-YYYYMMDD` snapshot date.
    pub(crate) fn undated(model: &str) -> &str {
        match model.rsplit_once('-') {
            Some((name, date)) if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) => {
                name
            }
            _ => model,
        }
    }

    /// Check if a model is a current (non-retired) catalog model.
    pub fn is_valid_model(model: &str) -> bool {
        all_models().contains(&undated(model))
    }
}

/// Configuration for the Anthropic API client
#[derive(Clone)]
pub struct Config {
    /// API key for authentication
    pub api_key: String,
    /// Admin API key for admin operations (optional)
    pub admin_key: Option<String>,
    /// Base URL for the API
    pub base_url: Url,
    /// Request timeout, for each attempt. An attempt must finish within it, unless
    /// its response is a stream or a file download. Those must not go quiet for
    /// longer than it, however long the whole response takes.
    pub timeout: Duration,
    /// Maximum number of retry attempts
    pub max_retries: u32,
    /// User agent string
    pub user_agent: String,
    /// Model name for your own use. The client does not read it: a request names
    /// its model, and is for [`DEFAULT_MODEL`] when it does not.
    pub default_model: String,
    /// For your own use. The client does not limit its rate; see
    /// [`utils::rate_limit`](crate::utils::rate_limit)
    pub enable_rate_limiting: bool,
    /// Requests per second, for your own use like `enable_rate_limiting`
    pub rate_limit_rps: u32,
    /// Version of the API to use, sent as `anthropic-version`
    pub api_version: ApiVersion,
}

impl std::fmt::Debug for Config {
    /// Leaves the keys out, so a logged configuration does not leak them.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("api_key", &"[redacted]")
            .field("admin_key", &self.admin_key.as_ref().map(|_| "[redacted]"))
            .field("base_url", &self.base_url.as_str())
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .field("user_agent", &self.user_agent)
            .field("default_model", &self.default_model)
            .field("enable_rate_limiting", &self.enable_rate_limiting)
            .field("rate_limit_rps", &self.rate_limit_rps)
            .field("api_version", &self.api_version)
            .finish()
    }
}

impl Config {
    /// Create a new configuration with the given API key
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        let api_key = api_key.into();
        if api_key.is_empty() {
            return Err(AnthropicError::config("API key cannot be empty"));
        }

        Ok(Self {
            api_key,
            admin_key: None,
            base_url: Self::default_base_url()?,
            timeout: DEFAULT_TIMEOUT,
            max_retries: 3,
            user_agent: Self::default_user_agent(),
            default_model: DEFAULT_MODEL.to_string(),
            enable_rate_limiting: true,
            rate_limit_rps: 50,
            api_version: ApiVersion::default(),
        })
    }

    /// Create configuration from environment variables
    ///
    /// A `.env` file in the working directory or above it is loaded into the
    /// environment of the process first. Variables that are already set win. A
    /// timeout or retry count that is not a number falls back to the default.
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok(); // Ignore errors if .env file doesn't exist

        let api_key = std::env::var("ANTHROPIC_API_KEY").map_err(|_| {
            AnthropicError::config("ANTHROPIC_API_KEY environment variable not set")
        })?;

        let admin_key = std::env::var("ANTHROPIC_ADMIN_KEY").ok();

        let base_url = match std::env::var("ANTHROPIC_BASE_URL") {
            Ok(url_str) => Url::parse(&url_str)
                .map_err(|e| AnthropicError::config(format!("Invalid base URL: {}", e)))?,
            Err(_) => Self::default_base_url()?,
        };

        let timeout = std::env::var("ANTHROPIC_TIMEOUT")
            .ok()
            .and_then(|t| t.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(DEFAULT_TIMEOUT);

        let max_retries = std::env::var("ANTHROPIC_MAX_RETRIES")
            .ok()
            .and_then(|r| r.parse().ok())
            .unwrap_or(3);

        let default_model =
            std::env::var("ANTHROPIC_DEFAULT_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string());

        let enable_rate_limiting = std::env::var("ANTHROPIC_ENABLE_RATE_LIMITING")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(true);

        let rate_limit_rps = std::env::var("ANTHROPIC_RATE_LIMIT_RPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(50);

        Ok(Self {
            api_key,
            admin_key,
            base_url,
            timeout,
            max_retries,
            user_agent: Self::default_user_agent(),
            default_model,
            enable_rate_limiting,
            rate_limit_rps,
            api_version: ApiVersion::default(),
        })
    }

    /// Set the admin API key
    pub fn with_admin_key(mut self, admin_key: impl Into<String>) -> Self {
        self.admin_key = Some(admin_key.into());
        self
    }

    /// Set the base URL
    pub fn with_base_url(mut self, base_url: Url) -> Self {
        self.base_url = base_url;
        self
    }

    /// Set the request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set the maximum number of retries
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set the user agent string
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Set the default model
    pub fn with_default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = model.into();
        self
    }

    /// Enable or disable rate limiting
    pub fn with_rate_limiting(mut self, enabled: bool) -> Self {
        self.enable_rate_limiting = enabled;
        self
    }

    /// Set the rate limit in requests per second
    pub fn with_rate_limit_rps(mut self, rps: u32) -> Self {
        self.rate_limit_rps = rps;
        self
    }

    /// Choose the version of the API to use.
    ///
    /// The default is the latest stable version, `2026-10-21`. It has no sampling
    /// parameters, and some administration fields have other names than in
    /// `2023-06-01`. Choose `2023-06-01` for requests that set `temperature`,
    /// `top_p` or `top_k`, and for a platform or model without the newer version,
    /// such as Claude 4.6 and earlier on Amazon Bedrock.
    ///
    /// ```
    /// use threatflux_anthropic_sdk::{ApiVersion, Config};
    ///
    /// # fn main() -> threatflux_anthropic_sdk::Result<()> {
    /// let config = Config::new("sk-ant-example")?.with_api_version(ApiVersion::V2023_06_01);
    /// assert_eq!(config.api_version.as_str(), "2023-06-01");
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_api_version(mut self, api_version: impl Into<ApiVersion>) -> Self {
        self.api_version = api_version.into();
        self
    }

    /// Get the default base URL
    fn default_base_url() -> Result<Url> {
        Url::parse("https://api.anthropic.com")
            .map_err(|e| AnthropicError::config(format!("Invalid default base URL: {}", e)))
    }

    /// Get the default user agent string
    fn default_user_agent() -> String {
        format!(
            "{}/{} (Rust {})",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            std::env::var("RUSTC_VERSION").unwrap_or_else(|_| "unknown".to_string())
        )
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        if self.api_key.is_empty() {
            return Err(AnthropicError::config("API key cannot be empty"));
        }

        if self.timeout.is_zero() {
            return Err(AnthropicError::config("Timeout must be greater than 0"));
        }

        if let Err(error) = HeaderValue::from_str(&self.user_agent) {
            return Err(AnthropicError::config(format!("User agent: {error}")));
        }

        if self.default_model.is_empty() {
            return Err(AnthropicError::config("Default model cannot be empty"));
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: "sk-ant-api03-placeholder".to_string(), // Placeholder key for default config
            admin_key: None,
            base_url: Url::parse("https://api.anthropic.com").unwrap(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: 3,
            user_agent: Self::default_user_agent(),
            default_model: DEFAULT_MODEL.to_string(),
            enable_rate_limiting: true,
            rate_limit_rps: 50,
            api_version: ApiVersion::default(),
        }
    }
}
