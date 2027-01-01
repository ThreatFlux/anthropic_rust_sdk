//! Utility modules for HTTP, retry logic, and rate limiting

pub mod http;
pub(crate) mod poll;
pub mod rate_limit;
pub mod retry;

// Re-export main utility types
pub use http::{HttpClient, RateLimitInfo, RateLimitWindow, RateLimits};
pub use rate_limit::{
    AdaptiveRateLimiter, RateLimitConfig, RateLimitError, RateLimitMiddleware, RateLimitStats,
    RateLimiter,
};
pub use retry::{ExponentialBackoff, RetryClient, RetryPolicy, RetryStats};
