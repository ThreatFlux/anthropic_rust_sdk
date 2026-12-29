//! Retry logic for handling transient failures

use crate::{
    config::Config,
    error::{AnthropicError, Result},
    types::HttpMethod,
    utils::http::{HttpClient, RateLimitInfo},
};
use reqwest::header::HeaderMap;
use serde::de::DeserializeOwned;
use std::{sync::Arc, time::Duration};
use url::Url;

/// Longest total wait between the attempts of one request.
const MAX_TOTAL_RETRY_DELAY: Duration = Duration::from_secs(300);

/// Shorten a delay by up to a quarter, so that clients that failed together do
/// not all return together.
fn with_jitter(delay: Duration) -> Duration {
    let sample = f64::from(uuid::Uuid::new_v4().as_bytes()[0]) / 255.0;
    delay.mul_f64(1.0 - 0.25 * sample)
}

/// A lightweight exponential backoff state machine used by the retry client.
#[derive(Debug, Clone)]
pub struct ExponentialBackoff {
    /// Initial delay between retries.
    pub initial_interval: Duration,
    /// Maximum delay between retries.
    pub max_interval: Duration,
    /// Delay growth factor applied after each attempt.
    pub multiplier: f64,
    /// Maximum total time the backoff sequence may consume.
    pub max_elapsed_time: Option<Duration>,
    /// Delay that will be returned on the next retry.
    pub current_interval: Duration,
    /// Total time already spent in retry delays.
    pub elapsed_time: Duration,
}

impl Default for ExponentialBackoff {
    fn default() -> Self {
        Self {
            initial_interval: Duration::from_millis(500),
            max_interval: Duration::from_secs(60),
            multiplier: 1.5,
            max_elapsed_time: Some(Duration::from_secs(900)),
            current_interval: Duration::ZERO,
            elapsed_time: Duration::ZERO,
        }
    }
}

impl ExponentialBackoff {
    /// Return the next delay in the backoff sequence.
    pub fn next_backoff(&mut self) -> Option<Duration> {
        let base_interval = self.initial_interval.min(self.max_interval);
        let delay = if self.current_interval == Duration::ZERO {
            base_interval
        } else {
            self.current_interval.min(self.max_interval)
        };

        if let Some(limit) = self.max_elapsed_time {
            if self.elapsed_time >= limit || self.elapsed_time.saturating_add(delay) > limit {
                return None;
            }
        }

        self.elapsed_time = self.elapsed_time.saturating_add(delay);

        let multiplier = if self.multiplier.is_finite() && self.multiplier > 0.0 {
            self.multiplier
        } else {
            1.0
        };

        let next_delay = Duration::from_secs_f64(
            (delay.as_secs_f64() * multiplier).min(self.max_interval.as_secs_f64()),
        );
        self.current_interval = next_delay.max(base_interval);

        Some(delay)
    }
}

/// Client wrapper that adds retry logic to HTTP requests
#[derive(Clone)]
pub struct RetryClient {
    http_client: HttpClient,
    config: Arc<Config>,
    stats: Arc<std::sync::Mutex<RetryStats>>,
}

impl RetryClient {
    /// Create a new retry client
    pub fn new(config: Arc<Config>) -> Self {
        let http_client = HttpClient::new(config.clone());
        Self::with_http_client(config, http_client)
    }

    /// Create a retry client that shares an existing connection pool
    pub(crate) fn with_http_client(config: Arc<Config>, http_client: HttpClient) -> Self {
        Self {
            http_client,
            config,
            stats: Arc::new(std::sync::Mutex::new(RetryStats::default())),
        }
    }

    /// Make an HTTP request with retry logic
    pub async fn request<T>(
        &self,
        method: HttpMethod,
        url: &Url,
        body: Option<serde_json::Value>,
        headers: HeaderMap,
        timeout: Duration,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let _start_time = std::time::Instant::now();
        let mut backoff = self.create_backoff();

        // Update total requests stat
        {
            let mut stats = self.stats.lock().unwrap();
            stats.total_requests += 1;
        }

        // Track attempt statistics

        for attempt in 0..=self.config.max_retries {
            match self
                .http_client
                .request(method, url, body.clone(), headers.clone(), timeout)
                .await
            {
                Ok(result) => {
                    if attempt == 0 {
                        let mut stats = self.stats.lock().unwrap();
                        stats.successful_first_try += 1;
                    } else {
                        let mut stats = self.stats.lock().unwrap();
                        stats.retried_requests += 1;
                        stats.total_retry_attempts += attempt as u64;
                    }
                    return Ok(result);
                }
                Err(error) => {
                    // Store error for potential return later

                    // Don't retry on final attempt
                    if attempt == self.config.max_retries {
                        let mut stats = self.stats.lock().unwrap();
                        stats.failed_requests += 1;
                        return Err(error);
                    }

                    // Check if we should retry this error
                    if !self.should_retry(&error) {
                        let mut stats = self.stats.lock().unwrap();
                        stats.failed_requests += 1;
                        return Err(error);
                    }

                    let Some(delay) = self.calculate_delay(&error, &mut backoff) else {
                        let mut stats = self.stats.lock().unwrap();
                        stats.failed_requests += 1;
                        return Err(error);
                    };

                    tracing::debug!(
                        "Request failed (attempt {}/{}), retrying in {:?}: {}",
                        attempt + 1,
                        self.config.max_retries + 1,
                        delay,
                        error
                    );

                    // Update retry delay stats
                    {
                        let mut stats = self.stats.lock().unwrap();
                        stats.total_retry_delay += delay;
                    }

                    tokio::time::sleep(delay).await;
                }
            }
        }

        // This should never be reached due to loop structure
        Err(AnthropicError::Unknown(anyhow::anyhow!(
            "All retry attempts failed"
        )))
    }

    /// Create exponential backoff configuration
    fn create_backoff(&self) -> ExponentialBackoff {
        ExponentialBackoff {
            initial_interval: Duration::from_millis(500),
            max_interval: Duration::from_secs(8),
            multiplier: 2.0,
            max_elapsed_time: Some(MAX_TOTAL_RETRY_DELAY),
            ..Default::default()
        }
    }

    /// Determine if an error should trigger a retry
    fn should_retry(&self, error: &AnthropicError) -> bool {
        match error {
            AnthropicError::Http(reqwest_error) => {
                // Retry on network errors (connection failed, timeout, etc.)
                reqwest_error.is_timeout()
                    || reqwest_error.is_connect()
                    || reqwest_error.is_request()
            }
            AnthropicError::Api { .. } => error.is_retryable(),
            AnthropicError::RateLimit(_) => true,
            AnthropicError::Timeout(_) => true,
            _ => false,
        }
    }

    /// Delay before the next attempt, or `None` when waiting is not worthwhile.
    ///
    /// Follows `retry-after` when the API sent one that is not zero. A wait that would take the
    /// total past [`MAX_TOTAL_RETRY_DELAY`] returns the error to the caller,
    /// who can read [`AnthropicError::retry_after`] from it.
    fn calculate_delay(
        &self,
        error: &AnthropicError,
        backoff: &mut ExponentialBackoff,
    ) -> Option<Duration> {
        let Some(retry_after) = error.retry_after().filter(|wait| !wait.is_zero()) else {
            return backoff.next_backoff().map(with_jitter);
        };
        backoff.elapsed_time = backoff.elapsed_time.saturating_add(retry_after);
        (backoff.elapsed_time <= MAX_TOTAL_RETRY_DELAY).then_some(retry_after)
    }

    /// Create a smart backoff that considers rate limit headers
    pub fn create_smart_backoff(&self, rate_limit_info: &RateLimitInfo) -> Duration {
        // If we have explicit retry-after header, use it
        if let Some(retry_after) = rate_limit_info.retry_after {
            return retry_after;
        }

        // If we have rate limit info, calculate intelligent delay
        if let Some(delay) = rate_limit_info.recommended_delay() {
            return delay;
        }

        // Fallback to default exponential backoff
        Duration::from_secs(1)
    }

    /// Get retry statistics
    pub fn stats(&self) -> RetryStats {
        self.stats.lock().unwrap().clone()
    }

    /// Reset retry statistics
    pub fn reset_stats(&self) {
        let mut stats = self.stats.lock().unwrap();
        *stats = RetryStats::default();
    }
}

/// Retry policy configuration
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Maximum number of retry attempts
    pub max_retries: u32,
    /// Initial delay between retries
    pub initial_delay: Duration,
    /// Maximum delay between retries
    pub max_delay: Duration,
    /// Backoff multiplier
    pub backoff_multiplier: f64,
    /// Maximum total time to spend retrying
    pub max_elapsed_time: Option<Duration>,
    /// Jitter to add to delays (prevents thundering herd)
    pub jitter: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(8),
            backoff_multiplier: 2.0,
            max_elapsed_time: Some(Duration::from_secs(300)),
            jitter: true,
        }
    }
}

impl RetryPolicy {
    /// Create a new retry policy
    pub fn new() -> Self {
        Self::default()
    }

    /// Set maximum number of retries
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set initial delay
    pub fn with_initial_delay(mut self, delay: Duration) -> Self {
        self.initial_delay = delay;
        self
    }

    /// Set maximum delay
    pub fn with_max_delay(mut self, delay: Duration) -> Self {
        self.max_delay = delay;
        self
    }

    /// Set backoff multiplier
    pub fn with_backoff_multiplier(mut self, multiplier: f64) -> Self {
        self.backoff_multiplier = multiplier;
        self
    }

    /// Set maximum elapsed time
    pub fn with_max_elapsed_time(mut self, duration: Duration) -> Self {
        self.max_elapsed_time = Some(duration);
        self
    }

    /// Enable/disable jitter
    pub fn with_jitter(mut self, jitter: bool) -> Self {
        self.jitter = jitter;
        self
    }

    /// Create exponential backoff from this policy
    pub fn create_backoff(&self) -> ExponentialBackoff {
        ExponentialBackoff {
            initial_interval: self.initial_delay,
            max_interval: self.max_delay,
            multiplier: self.backoff_multiplier,
            max_elapsed_time: self.max_elapsed_time,
            ..Default::default()
        }
    }
}

/// Retry statistics for monitoring
#[derive(Debug, Clone, Default)]
pub struct RetryStats {
    /// Total number of requests attempted
    pub total_requests: u64,
    /// Number of requests that succeeded on first try
    pub successful_first_try: u64,
    /// Number of requests that required retries
    pub retried_requests: u64,
    /// Number of requests that failed after all retries
    pub failed_requests: u64,
    /// Total number of retry attempts made
    pub total_retry_attempts: u64,
    /// Total time spent waiting for retries
    pub total_retry_delay: Duration,
}

impl RetryStats {
    /// Get success rate (requests that eventually succeeded)
    pub fn success_rate(&self) -> f64 {
        if self.total_requests == 0 {
            return 1.0;
        }

        let successful = self.total_requests - self.failed_requests;
        successful as f64 / self.total_requests as f64
    }

    /// Get retry rate (requests that required retries)
    pub fn retry_rate(&self) -> f64 {
        if self.total_requests == 0 {
            return 0.0;
        }

        self.retried_requests as f64 / self.total_requests as f64
    }

    /// Get average retries per request
    pub fn average_retries(&self) -> f64 {
        if self.total_requests == 0 {
            return 0.0;
        }

        self.total_retry_attempts as f64 / self.total_requests as f64
    }
}
