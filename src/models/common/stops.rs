use super::*;

/// Stop reason enumeration
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StopReason {
    /// Hit maximum tokens limit
    MaxTokens,
    /// Natural end of message
    EndTurn,
    /// Stop sequence encountered
    StopSequence,
    /// Tool use requested
    ToolUse,
    /// Model paused and expects the conversation to continue
    PauseTurn,
    /// Response was declined for safety/policy reasons
    Refusal,
    /// Model context window was exhausted.
    ModelContextWindowExceeded,
    /// The server time limit was reached before the response ended.
    ServerTimeout,
    /// The response is the summary that a compaction request asked for.
    Compaction,
    /// The output did not match the requested schema. Discard the response and
    /// run none of its tool calls; sending the request again can succeed.
    SchemaEnforcementFailed,
    /// An unfamiliar API reason, preserved exactly.
    Unknown(String),
}

/// Structured detail accompanying a `refusal` (and other) stop reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct StopDetails {
    /// Detail type (e.g. `"refusal"`).
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub detail_type: Option<String>,
    /// Policy category, e.g. `"cyber"`, `"bio"`, `"reasoning_extraction"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Human-readable explanation, when provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Recommended model to retry with, when provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_model: Option<String>,
    /// Opaque token used to redeem fallback credit on a retry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_credit_token: Option<String>,
    /// Whether the refusal token can be redeemed with assistant-prefill form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_has_prefill_claim: Option<bool>,
    /// Whether the turn can be continued with a token, when the request enabled
    /// `resumption`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumption: Option<ResumptionState>,
    /// Forward-compatible extra fields.
    #[serde(flatten, default)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Whether a stopped turn can be continued, and with which token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ResumptionState {
    /// Send the token back, with the response's content as the last assistant message
    Available {
        /// Opaque continuation token
        token: String,
    },
    /// Another model can take over the refused turn with this token
    AvailableOnOtherModel {
        /// Opaque continuation token
        token: String,
    },
    /// This stop has no token
    Unavailable,
    /// A state this SDK does not know, as sent
    #[serde(untagged)]
    Unknown(serde_json::Value),
}

impl StopDetails {
    /// The token that continues this turn on the same model, if there is one.
    pub fn resumption_token(&self) -> Option<&str> {
        match self.resumption.as_ref()? {
            ResumptionState::Available { token } => Some(token),
            _ => None,
        }
    }
}

impl StopReason {
    /// The exact API wire value.
    pub fn as_str(&self) -> &str {
        match self {
            Self::MaxTokens => "max_tokens",
            Self::EndTurn => "end_turn",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::Refusal => "refusal",
            Self::ModelContextWindowExceeded => "model_context_window_exceeded",
            Self::ServerTimeout => "server_timeout",
            Self::Compaction => "compaction",
            Self::SchemaEnforcementFailed => "schema_enforcement_failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for StopReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for StopReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(deserializer)?.as_str() {
            "max_tokens" => Self::MaxTokens,
            "end_turn" => Self::EndTurn,
            "stop_sequence" => Self::StopSequence,
            "tool_use" => Self::ToolUse,
            "pause_turn" => Self::PauseTurn,
            "refusal" => Self::Refusal,
            "model_context_window_exceeded" => Self::ModelContextWindowExceeded,
            "server_timeout" => Self::ServerTimeout,
            "compaction" => Self::Compaction,
            "schema_enforcement_failed" => Self::SchemaEnforcementFailed,
            value => Self::Unknown(value.to_owned()),
        })
    }
}
