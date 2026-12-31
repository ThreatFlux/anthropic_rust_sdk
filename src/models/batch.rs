//! Message batch-related data models

use super::macros::open_string_enum;
use super::message::{MessageRequest, MessageResponse};
use crate::error::{ErrorBody, ErrorObject};
use crate::types::PaginatedResponse;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

open_string_enum! {
    /// Processing status of a message batch.
    ///
    /// The API reports `in_progress`, `canceling` and `ended`. The other
    /// variants are kept for source compatibility and are not returned today.
    pub enum MessageBatchStatus {
        /// Batch is being processed
        InProgress = "in_progress",
        /// Cancellation was requested and in-flight requests are finishing. The
        /// batch still moves on to [`MessageBatchStatus::Completed`].
        Canceling = "canceling",
        /// Processing ended (`"ended"` on the wire). Individual requests may
        /// still have errored, expired or been canceled: see
        /// [`MessageBatch::request_counts`].
        Completed = "ended" | "completed",
        /// Batch failed (not returned by the current API)
        Failed = "failed",
        /// Batch was cancelled (not returned by the current API, which reports
        /// a canceled batch as ended with
        /// [`MessageBatch::cancel_initiated_at`] set)
        Cancelled = "cancelled" | "canceled",
        /// Batch is waiting to be processed (not returned by the current API)
        Pending = "pending",
    }
}

/// A batch of message requests
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatch {
    /// Unique identifier for the batch
    pub id: String,
    /// Object type (always "message_batch")
    #[serde(rename = "type")]
    pub object_type: String,
    /// Current processing status
    pub processing_status: MessageBatchStatus,
    /// Number of requests in each status
    pub request_counts: RequestCounts,
    /// When the batch was created
    pub created_at: Timestamp,
    /// Not a field of the API
    #[serde(default)]
    pub in_progress_at: Option<Timestamp>,
    /// When the batch processing completed
    #[serde(default, alias = "ended_at")]
    pub completed_at: Option<Timestamp>,
    /// Not a field of the API. Use `cancel_initiated_at`
    #[serde(default)]
    pub cancelled_at: Option<Timestamp>,
    /// When cancellation was requested, if it was
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_initiated_at: Option<Timestamp>,
    /// When the batch was archived and its results became unavailable
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<Timestamp>,
    /// Not a field of the API
    #[serde(default)]
    pub failed_at: Option<Timestamp>,
    /// When the batch expires (if not processed)
    pub expires_at: Timestamp,
    /// Not a field of the API. Each result holds the error of its request
    #[serde(default)]
    pub error: Option<BatchError>,
    /// Not a field of the API. Use `results_url`
    #[serde(default)]
    pub results_file_id: Option<String>,
    /// URL to download the batch results (Anthropic's primary delivery mechanism)
    #[serde(default)]
    pub results_url: Option<String>,
}

/// Request counts for a batch.
///
/// Every count except `processing` stays zero until the whole batch has ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "RequestCountsWire")]
pub struct RequestCounts {
    /// Total number of requests. The API does not send it, so it is the sum of
    /// the other counts.
    pub total: u32,
    /// Number of completed/succeeded requests
    pub completed: u32,
    /// Number of failed/errored requests
    pub failed: u32,
    /// Number of cancelled requests
    pub cancelled: u32,
    /// Number of requests still processing
    pub processing: u32,
    /// Number of requests that expired
    pub expired: u32,
}

#[derive(Deserialize)]
struct RequestCountsWire {
    total: Option<u32>,
    #[serde(alias = "succeeded", default)]
    completed: u32,
    #[serde(alias = "errored", default)]
    failed: u32,
    #[serde(alias = "canceled", default)]
    cancelled: u32,
    #[serde(default)]
    processing: u32,
    #[serde(default)]
    expired: u32,
}

impl From<RequestCountsWire> for RequestCounts {
    fn from(wire: RequestCountsWire) -> Self {
        let sum = [
            wire.completed,
            wire.failed,
            wire.cancelled,
            wire.processing,
            wire.expired,
        ]
        .into_iter()
        .fold(0u32, u32::saturating_add);
        Self {
            total: wire.total.unwrap_or(sum),
            completed: wire.completed,
            failed: wire.failed,
            cancelled: wire.cancelled,
            processing: wire.processing,
            expired: wire.expired,
        }
    }
}

/// Batch error information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchError {
    /// Error type
    #[serde(rename = "type")]
    pub error_type: String,
    /// Error message
    pub message: String,
    /// Additional error details
    pub details: Option<HashMap<String, serde_json::Value>>,
}

/// Request to create a message batch
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatchCreateRequest {
    /// List of batch requests
    pub requests: Vec<BatchRequestItem>,
}

impl MessageBatchCreateRequest {
    /// Create a new batch request
    pub fn new() -> Self {
        Self {
            requests: Vec::new(),
        }
    }

    /// Add a request to the batch
    pub fn add_request_item(mut self, item: BatchRequestItem) -> Self {
        self.requests.push(item);
        self
    }

    /// Add a simple request to the batch (convenience method)
    pub fn add_request(
        mut self,
        custom_id: impl Into<String>,
        model: impl Into<String>,
        message: impl Into<String>,
        max_tokens: u32,
    ) -> Self {
        let request = MessageRequest::new()
            .model(model)
            .max_tokens(max_tokens)
            .add_user_message(message);

        let item = BatchRequestItem::new(custom_id, request);
        self.requests.push(item);
        self
    }
}

impl Default for MessageBatchCreateRequest {
    fn default() -> Self {
        Self::new()
    }
}

/// Individual request item in a batch
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRequestItem {
    /// Custom ID for tracking this request
    pub custom_id: String,
    /// The message request
    pub params: MessageRequest,
}

impl BatchRequestItem {
    /// Create a new batch request item
    pub fn new(custom_id: impl Into<String>, params: MessageRequest) -> Self {
        Self {
            custom_id: custom_id.into(),
            params,
        }
    }
}

/// Generic message batch request (for backward compatibility)
pub type MessageBatchRequest = MessageBatchCreateRequest;

/// Response when listing message batches
pub type MessageBatchListResponse = PaginatedResponse<MessageBatch>;

/// Result of a batch request
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchResult {
    /// Custom ID from the request
    pub custom_id: String,
    /// Result type
    #[serde(rename = "type")]
    pub result_type: String,
    /// The message response (if successful)
    pub message: Option<MessageResponse>,
    /// Error information (if failed)
    pub error: Option<BatchResultError>,
}

/// A single line in `/messages/batches/{id}/results` output
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatchResultEntry {
    /// Custom ID from the original batch request
    pub custom_id: String,
    /// Result payload
    pub result: MessageBatchResult,
}

/// Result payload for a single batch entry
// `Succeeded` carries a full `MessageResponse` and is the common case, so the
// size disparity with the small error/terminal variants is expected.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MessageBatchResult {
    /// The request completed successfully
    Succeeded {
        /// Message response generated by Claude
        message: MessageResponse,
    },
    /// The request failed with an error
    Errored {
        /// Error details
        error: BatchResultError,
    },
    /// The request was canceled before completion
    #[serde(rename = "canceled", alias = "cancelled")]
    Canceled {},
    /// The request expired before completion
    Expired {},
}

impl MessageBatchResult {
    /// Whether this entry is successful
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Succeeded { .. })
    }

    /// Get the message response when successful
    pub fn message(&self) -> Option<&MessageResponse> {
        match self {
            Self::Succeeded { message } => Some(message),
            _ => None,
        }
    }

    /// Get error details when failed
    pub fn error(&self) -> Option<&BatchResultError> {
        match self {
            Self::Errored { error } => Some(error),
            _ => None,
        }
    }
}

/// Error information for a failed batch request.
///
/// The API nests it as `{"type": "error", "error": {"type", "message"},
/// "request_id"}`; this type holds the inner error plus the request ID. The
/// flat `{"type", "message"}` form is accepted when reading too.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ErrorBody", into = "BatchResultErrorWire")]
pub struct BatchResultError {
    /// Error type, such as `invalid_request_error`
    pub error_type: String,
    /// Error message
    pub message: String,
    /// Structured details, when the API sends them
    pub details: Option<serde_json::Value>,
    /// ID of the failed request, for support
    pub request_id: Option<String>,
}

/// The nested form, which is what gets written.
#[derive(Serialize)]
struct BatchResultErrorWire {
    #[serde(rename = "type")]
    kind: &'static str,
    error: ErrorObject,
    request_id: Option<String>,
}

impl TryFrom<ErrorBody> for BatchResultError {
    type Error = &'static str;

    fn try_from(mut body: ErrorBody) -> Result<Self, Self::Error> {
        let request_id = body.request_id.take();
        let error = body
            .into_object()
            .ok_or("batch error without a type and message")?;
        Ok(Self {
            error_type: error.error_type,
            message: error.message,
            details: error.details,
            request_id,
        })
    }
}

impl From<BatchResultError> for BatchResultErrorWire {
    fn from(error: BatchResultError) -> Self {
        Self {
            kind: "error",
            error: ErrorObject {
                error_type: error.error_type,
                message: error.message,
                details: error.details,
            },
            request_id: error.request_id,
        }
    }
}

impl MessageBatch {
    /// Check if the batch is complete
    pub fn is_complete(&self) -> bool {
        matches!(
            self.processing_status,
            MessageBatchStatus::Completed
                | MessageBatchStatus::Failed
                | MessageBatchStatus::Cancelled
        )
    }

    /// Whether processing ended. That says nothing about the requests, which can
    /// all have failed: see `request_counts`
    pub fn is_successful(&self) -> bool {
        matches!(self.processing_status, MessageBatchStatus::Completed)
    }

    /// Check if the batch failed
    pub fn is_failed(&self) -> bool {
        matches!(self.processing_status, MessageBatchStatus::Failed)
    }

    /// Check if the batch ended after a cancellation request.
    ///
    /// Requests that finished before the cancellation took effect still have
    /// results. See [`MessageBatch::is_canceling`] for one that is winding down.
    pub fn is_cancelled(&self) -> bool {
        match self.processing_status {
            MessageBatchStatus::Cancelled => true,
            MessageBatchStatus::Completed => self.cancel_initiated_at.is_some(),
            _ => false,
        }
    }

    /// Check if cancellation was requested and the batch has not ended yet
    pub fn is_canceling(&self) -> bool {
        matches!(self.processing_status, MessageBatchStatus::Canceling)
    }

    /// Share of requests that are done, in percent.
    ///
    /// The API counts them only once the whole batch has ended, so until then
    /// this is 0.
    pub fn completion_percentage(&self) -> f64 {
        if self.request_counts.total == 0 {
            return 0.0;
        }

        let completed = self.request_counts.completed
            + self.request_counts.failed
            + self.request_counts.cancelled
            + self.request_counts.expired;
        (completed as f64 / self.request_counts.total as f64) * 100.0
    }

    /// Share of requests that succeeded, in percent, among those that succeeded or
    /// failed. Canceled and expired ones are left out.
    pub fn success_rate(&self) -> f64 {
        let total_processed = self.request_counts.completed + self.request_counts.failed;
        if total_processed == 0 {
            return 0.0;
        }

        (self.request_counts.completed as f64 / total_processed as f64) * 100.0
    }

    /// Whether `expires_at` has passed. That is also so for an old batch that
    /// finished in time.
    pub fn is_expired(&self) -> bool {
        Timestamp::now() > self.expires_at
    }

    /// Time from `in_progress_at` to the end of the batch.
    ///
    /// The API does not send `in_progress_at`, so this is `None` for its batches.
    /// Take the time from `created_at` to `completed_at` instead.
    pub fn processing_duration(&self) -> Option<jiff::SignedDuration> {
        match (
            self.in_progress_at,
            self.completed_at.or(self.failed_at).or(self.cancelled_at),
        ) {
            (Some(start), Some(end)) => Some(end - start),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Shape from https://platform.claude.com/docs/en/api/messages/batches/cancel
    fn batch(status: &str) -> serde_json::Value {
        json!({
            "id": "msgbatch_013Zva2CMHLNnXjNJJKqJ2EF",
            "type": "message_batch",
            "archived_at": null,
            "cancel_initiated_at": "2024-08-20T18:37:24.100435Z",
            "created_at": "2024-08-20T18:37:24.100435Z",
            "ended_at": null,
            "expires_at": "2024-08-21T18:37:24.100435Z",
            "processing_status": status,
            "request_counts": {
                "canceled": 10, "errored": 30, "expired": 10,
                "processing": 100, "succeeded": 50
            },
            "results_url": null
        })
    }

    #[test]
    fn canceling_and_future_statuses_parse_and_round_trip() {
        let canceling: MessageBatch = serde_json::from_value(batch("canceling")).unwrap();
        assert!(canceling.is_canceling());
        assert!(!canceling.is_complete());
        assert!(!canceling.is_cancelled());
        assert!(canceling.cancel_initiated_at.is_some());

        let future: MessageBatch = serde_json::from_value(batch("paused")).unwrap();
        assert_eq!(
            future.processing_status,
            MessageBatchStatus::Unknown("paused".into())
        );
        assert_eq!(
            serde_json::to_value(&future).unwrap()["processing_status"],
            "paused"
        );

        let ended: MessageBatch = serde_json::from_value(batch("ended")).unwrap();
        assert!(ended.is_complete() && ended.is_cancelled());
    }

    #[test]
    fn request_total_is_the_sum_of_the_documented_counts() {
        let batch: MessageBatch = serde_json::from_value(batch("in_progress")).unwrap();
        assert_eq!(batch.request_counts.total, 200);
        assert_eq!(batch.completion_percentage(), 50.0);
    }

    #[test]
    fn errored_row_uses_the_nested_error_response() {
        let wire = json!({
            "custom_id": "second",
            "result": {
                "type": "errored",
                "error": {
                    "type": "error",
                    "error": {
                        "type": "invalid_request_error",
                        "message": "max_tokens: Field required"
                    },
                    "request_id": "req_011CSHoEeqs5C35K2UUqR7Fy"
                }
            }
        });
        let entry: MessageBatchResultEntry = serde_json::from_value(wire.clone()).unwrap();
        let error = entry.result.error().unwrap();
        assert_eq!(error.error_type, "invalid_request_error");
        assert_eq!(error.message, "max_tokens: Field required");
        assert_eq!(
            error.request_id.as_deref(),
            Some("req_011CSHoEeqs5C35K2UUqR7Fy")
        );
        assert_eq!(serde_json::to_value(&entry).unwrap(), wire);

        let mut flat = json!({"type": "api_error", "message": "x"});
        let error: BatchResultError = serde_json::from_value(flat.clone()).unwrap();
        assert_eq!(error.error_type, "api_error");
        assert_eq!((error.details, error.request_id), (None, None));
        flat["details"] = json!({"error_code": "y"});
        flat["request_id"] = json!("req_1");
        let error: BatchResultError = serde_json::from_value(flat).unwrap();
        assert_eq!(error.details, Some(json!({"error_code": "y"})));
        assert_eq!(error.request_id.as_deref(), Some("req_1"));
        assert!(serde_json::from_value::<BatchResultError>(json!({"type": "error"})).is_err());
    }
}
