//! HTTP client utilities

use crate::{
    config::Config,
    error::{is_retryable_status, AnthropicError, Result},
    types::HttpMethod,
};
use reqwest::{header::HeaderMap, multipart::Form, redirect::Policy, Client, ClientBuilder};
use serde::de::DeserializeOwned;
use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use url::Url;

/// Longest wait for a TCP and TLS connection when the configured timeout is longer.
const MAX_CONNECT_TIMEOUT: Duration = Duration::from_secs(60);

/// Most bytes of an error body that are read. A documented error is far shorter.
const MAX_ERROR_BODY: usize = 64 * 1024;

/// Longest chain of redirects to follow for one request.
const MAX_REDIRECTS: usize = 10;

/// Longest wait for an error body once its headers are here.
const MAX_ERROR_BODY_WAIT: Duration = Duration::from_secs(10);

/// HTTP client wrapper for making API requests
#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    /// Used for streamed bodies. Reqwest's total timeout runs until the body
    /// ends, so this client bounds the wait between reads instead.
    stream_client: Client,
    rate_limits: Arc<Mutex<Option<RateLimits>>>,
}

impl HttpClient {
    /// Create a new HTTP client
    pub fn new(config: Arc<Config>) -> Self {
        // A request can set a longer timeout than the configured one, so that
        // must not limit the connection here. The total timeout still does.
        let client = Self::build_client(&config, |builder| {
            builder
                .connect_timeout(MAX_CONNECT_TIMEOUT)
                .timeout(config.timeout)
        });
        // No total timeout here, so a short configured one has to apply.
        let stream_client = Self::build_client(&config, |builder| {
            builder
                .connect_timeout(config.timeout.min(MAX_CONNECT_TIMEOUT))
                .read_timeout(config.timeout)
        });

        Self {
            client,
            stream_client,
            rate_limits: Arc::default(),
        }
    }

    /// Rate limits reported by the latest response that carried any.
    pub fn rate_limits(&self) -> Option<RateLimits> {
        self.lock_rate_limits().clone()
    }

    fn lock_rate_limits(&self) -> MutexGuard<'_, Option<RateLimits>> {
        self.rate_limits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Send a request and record the rate limits its response reports.
    async fn send(&self, request: reqwest::RequestBuilder) -> Result<reqwest::Response> {
        let response = request.send().await.map_err(AnthropicError::Http)?;
        let limits = RateLimits::from_headers(response.headers());
        if limits != RateLimits::default() {
            *self.lock_rate_limits() = Some(limits);
        }
        Ok(response)
    }

    fn build_client(
        config: &Config,
        timeouts: impl FnOnce(ClientBuilder) -> ClientBuilder,
    ) -> Client {
        let mut builder = timeouts(
            ClientBuilder::new()
                .user_agent(&config.user_agent)
                .redirect(same_origin_redirects()),
        );

        // Configure TLS
        #[cfg(feature = "native-tls")]
        {
            builder = builder.use_native_tls();
        }

        #[cfg(feature = "rustls-tls")]
        {
            builder = builder.use_rustls_tls();
        }

        builder.build().expect("Failed to create HTTP client")
    }

    /// Helper method to build request with common configuration
    fn build_request_builder(
        client: &Client,
        method: HttpMethod,
        url: &Url,
        headers: HeaderMap,
        timeout: Option<Duration>,
    ) -> reqwest::RequestBuilder {
        let request_builder = match method {
            HttpMethod::Get => client.get(url.clone()),
            HttpMethod::Post => client.post(url.clone()),
            HttpMethod::Put => client.put(url.clone()),
            HttpMethod::Patch => client.patch(url.clone()),
            HttpMethod::Delete => client.delete(url.clone()),
        }
        .headers(headers);

        match timeout {
            Some(timeout) => request_builder.timeout(timeout),
            None => request_builder,
        }
    }

    /// Make an HTTP request and parse the JSON response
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
        let request_builder =
            Self::build_request_builder(&self.client, method, url, headers, Some(timeout));
        let request_builder = if let Some(body) = body {
            request_builder.json(&body)
        } else {
            request_builder
        };

        let response = self.send(request_builder).await?;
        self.handle_response(response).await
    }

    /// Make a streaming HTTP request with a deadline for the whole response,
    /// body included.
    ///
    /// The status is not checked: an error response is returned as `Ok` here.
    ///
    /// Use [`HttpClient::request_stream_with_deadline`] with `None` for a stream
    /// that may run for as long as data keeps arriving.
    pub async fn request_stream(
        &self,
        method: HttpMethod,
        url: &Url,
        body: Option<serde_json::Value>,
        headers: HeaderMap,
        timeout: Duration,
    ) -> Result<reqwest::Response> {
        self.request_stream_with_deadline(method, url, body, headers, Some(timeout))
            .await
    }

    /// Make a streaming HTTP request.
    ///
    /// The status is not checked: an error response is returned as `Ok` here.
    ///
    /// The configured timeout bounds the wait for the response head and for
    /// each read of the body, and starts again whenever data arrives. A
    /// `deadline` replaces it: the request, body included, may take that long
    /// however the time is spread.
    pub async fn request_stream_with_deadline(
        &self,
        method: HttpMethod,
        url: &Url,
        body: Option<serde_json::Value>,
        headers: HeaderMap,
        deadline: Option<Duration>,
    ) -> Result<reqwest::Response> {
        // `stream_client` limits every read. The timeout of `client` covers the
        // whole request instead, and the deadline overrides it.
        let client = match deadline {
            Some(_) => &self.client,
            None => &self.stream_client,
        };
        let request_builder = Self::build_request_builder(client, method, url, headers, deadline);
        let request_builder = if let Some(body) = body {
            request_builder.json(&body)
        } else {
            request_builder
        };

        self.send(request_builder).await
    }

    /// Make a multipart form request (for file uploads)
    pub async fn request_multipart<T>(
        &self,
        method: HttpMethod,
        url: &Url,
        form: Form,
        headers: HeaderMap,
        timeout: Duration,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // Validate method for multipart requests
        if !matches!(
            method,
            HttpMethod::Post | HttpMethod::Put | HttpMethod::Patch
        ) {
            return Err(AnthropicError::invalid_input(
                "Multipart requests only support POST, PUT, and PATCH methods",
            ));
        }

        let request_builder =
            Self::build_request_builder(&self.client, method, url, headers, Some(timeout));
        let request_builder = request_builder.multipart(form);

        let response = self.send(request_builder).await?;
        self.handle_response(response).await
    }

    /// Handle HTTP response and parse JSON or return errors
    async fn handle_response<T>(&self, response: reqwest::Response) -> Result<T>
    where
        T: DeserializeOwned,
    {
        Ok(error_for_status(response).await?.json().await?)
    }

    /// Check if a status code indicates a client error (4xx)
    pub fn is_client_error(status_code: u16) -> bool {
        (400..500).contains(&status_code)
    }

    /// Check if a status code indicates a server error (5xx)
    pub fn is_server_error(status_code: u16) -> bool {
        (500..600).contains(&status_code)
    }

    /// Check if a request should be retried based on status code
    pub fn should_retry(status_code: u16) -> bool {
        is_retryable_status(status_code)
    }

    /// Read the request rate limit from response headers.
    ///
    /// Reads `anthropic-ratelimit-requests-*`, and the generic `x-ratelimit-*`
    /// that some gateways send instead. [`RateLimits::from_headers`] also
    /// covers the token limits.
    pub fn parse_rate_limit_headers(headers: &HeaderMap) -> RateLimitInfo {
        let requests = RateLimitWindow::from_headers(headers, "anthropic-ratelimit-requests");
        let generic = |name: &str| header_str(headers, &format!("x-ratelimit-{name}"));
        let count = |name: &str| generic(name).and_then(|value| value.parse().ok());
        let narrow = |value: Option<u64>| value.and_then(|value| u32::try_from(value).ok());

        RateLimitInfo {
            remaining: narrow(requests.remaining).or_else(|| count("remaining")),
            limit: narrow(requests.limit).or_else(|| count("limit")),
            reset: requests.reset.or_else(|| {
                generic("reset")
                    .and_then(|value| value.parse().ok())
                    .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
            }),
            retry_after: crate::error::parse_retry_after(headers),
        }
    }
}

/// Follow a redirect only within the origin of the request.
///
/// Reqwest removes `Authorization` from a request that goes to another origin,
/// but not `x-api-key`, so following one would hand the key to that server. The
/// redirect is returned as the response instead, which makes it an API error.
fn same_origin_redirects() -> Policy {
    Policy::custom(|attempt| {
        let previous = attempt.previous();
        let same_origin = previous
            .last()
            .is_some_and(|url| url.origin() == attempt.url().origin());
        if !same_origin {
            attempt.stop()
        } else if previous.len() > MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else {
            attempt.follow()
        }
    })
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Return a successful response as is, or the API error it carries.
///
/// The status and headers are enough for an error, so its body is read only up
/// to a limit in size and time.
pub(crate) async fn error_for_status(response: reqwest::Response) -> Result<reqwest::Response> {
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let (body, complete) = read_error_body(response).await;
    let mut error = AnthropicError::from_response_parts(status, &headers, &body);
    if let AnthropicError::Api {
        message,
        error_type: None,
        ..
    } = &mut error
    {
        if !complete {
            message.push_str(" [the rest of the body was not read]");
        }
    }
    Err(error)
}

/// The start of an error body, and whether that is all of it.
async fn read_error_body(mut response: reqwest::Response) -> (String, bool) {
    let mut body = Vec::new();
    let read = async {
        while let Ok(chunk) = response.chunk().await {
            let Some(chunk) = chunk else { return true };
            let room = MAX_ERROR_BODY - body.len();
            body.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if chunk.len() > room {
                break;
            }
        }
        false
    };
    let complete = tokio::time::timeout(MAX_ERROR_BODY_WAIT, read)
        .await
        .unwrap_or(false);
    if !complete {
        // The cut can fall inside a character.
        if let Err(error) = std::str::from_utf8(&body) {
            if error.error_len().is_none() {
                body.truncate(error.valid_up_to());
            }
        }
    }
    (String::from_utf8_lossy(&body).into_owned(), complete)
}

/// One rate limit: how much is allowed, how much is left and when it refills.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RateLimitWindow {
    /// Most allowed in the window
    pub limit: Option<u64>,
    /// Left in the window; token counts are rounded to the nearest thousand
    pub remaining: Option<u64>,
    /// When the limit is fully replenished
    pub reset: Option<jiff::Timestamp>,
}

impl RateLimitWindow {
    fn from_headers(headers: &HeaderMap, prefix: &str) -> Self {
        let read = |name: &str| header_str(headers, &format!("{prefix}-{name}"));
        Self {
            limit: read("limit").and_then(|value| value.parse().ok()),
            remaining: read("remaining").and_then(|value| value.parse().ok()),
            reset: read("reset").and_then(|value| value.parse().ok()),
        }
    }
}

/// Every rate limit that the API reports on a response.
///
/// A window's fields are `None` when the response leaves its headers out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RateLimits {
    /// Requests per minute
    pub requests: RateLimitWindow,
    /// Whichever token limit is the most restrictive right now
    pub tokens: RateLimitWindow,
    /// Input tokens per minute
    pub input_tokens: RateLimitWindow,
    /// Output tokens per minute
    pub output_tokens: RateLimitWindow,
    /// Priority Tier input tokens
    pub priority_input_tokens: RateLimitWindow,
    /// Priority Tier output tokens
    pub priority_output_tokens: RateLimitWindow,
}

impl RateLimits {
    /// Read the `anthropic-ratelimit-*` and `anthropic-priority-*` headers.
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let window = |prefix| RateLimitWindow::from_headers(headers, prefix);
        Self {
            requests: window("anthropic-ratelimit-requests"),
            tokens: window("anthropic-ratelimit-tokens"),
            input_tokens: window("anthropic-ratelimit-input-tokens"),
            output_tokens: window("anthropic-ratelimit-output-tokens"),
            priority_input_tokens: window("anthropic-priority-input-tokens"),
            priority_output_tokens: window("anthropic-priority-output-tokens"),
        }
    }
}

/// Rate limit information from response headers
#[derive(Debug, Clone)]
pub struct RateLimitInfo {
    /// Number of requests remaining in current window
    pub remaining: Option<u32>,
    /// Total requests allowed in current window
    pub limit: Option<u32>,
    /// When the rate limit window resets
    pub reset: Option<jiff::Timestamp>,
    /// How long to wait before retrying: `retry-after-ms` if it holds a usable
    /// number, otherwise `retry-after`, in seconds or as an HTTP date
    pub retry_after: Option<Duration>,
}

impl RateLimitInfo {
    /// Check if we're approaching the rate limit
    pub fn is_approaching_limit(&self, threshold: f32) -> bool {
        match (self.remaining, self.limit) {
            (Some(remaining), Some(limit)) => {
                let usage_ratio = 1.0 - (remaining as f32 / limit as f32);
                usage_ratio >= threshold
            }
            _ => false,
        }
    }

    /// Get the recommended delay before next request
    pub fn recommended_delay(&self) -> Option<Duration> {
        if let Some(retry_after) = self.retry_after {
            return Some(retry_after);
        }

        // If we're close to the limit and have reset time, calculate delay
        if self.is_approaching_limit(0.8) {
            if let Some(reset_time) = self.reset {
                let now = jiff::Timestamp::now();
                if reset_time > now {
                    let delay = Duration::try_from(reset_time.duration_since(now))
                        .unwrap_or(Duration::from_secs(1));
                    return Some(delay.min(Duration::from_secs(60))); // Cap at 1 minute
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::{stream, Stream, StreamExt};

    type Chunk = std::result::Result<&'static str, std::io::Error>;

    async fn error_from(body: impl Stream<Item = Chunk> + Send + 'static) -> (String, bool) {
        let body = reqwest::Body::wrap_stream(body);
        let response = http::Response::builder().status(503).body(body).unwrap();
        let error = error_for_status(response.into()).await.unwrap_err();
        assert_eq!(error.status_code(), Some(503));
        let AnthropicError::Api {
            message,
            error_type,
            ..
        } = error
        else {
            panic!("not an API error");
        };
        (message, error_type.is_some())
    }

    #[tokio::test(start_paused = true)]
    async fn a_slow_error_body_is_read_for_a_limited_time() {
        let started = tokio::time::Instant::now();
        let body = stream::repeat("x").then(|byte| async move {
            tokio::time::sleep(Duration::from_millis(900)).await;
            Ok(byte)
        });
        let expected = "xxxxxxxxxxx [the rest of the body was not read]";
        assert_eq!(error_from(body).await, (expected.into(), false));
        assert_eq!(started.elapsed().as_secs(), MAX_ERROR_BODY_WAIT.as_secs());
    }

    #[tokio::test(start_paused = true)]
    async fn what_arrived_before_the_body_failed_is_kept() {
        let documented = r#"{"type":"error","error":{"type":"overloaded_error","message":"Busy"}}"#;
        let stalled = stream::iter([Ok(documented)]).chain(stream::pending());
        assert_eq!(error_from(stalled).await, ("Busy".into(), true));

        let broken = stream::iter([Ok("<html>"), Err(std::io::Error::other("reset"))]);
        let expected = "<html> [the rest of the body was not read]";
        assert_eq!(error_from(broken).await, (expected.into(), false));

        let empty = stream::iter([Err(std::io::Error::other("reset"))]);
        let expected = "HTTP 503 [the rest of the body was not read]";
        assert_eq!(error_from(empty).await, (expected.into(), false));
    }

    #[tokio::test]
    async fn an_error_body_of_exactly_the_limit_is_complete() {
        let chunk: &'static str = "x".repeat(MAX_ERROR_BODY / 4).leak();
        let body = stream::iter((0..4).map(move |_| Ok(chunk)));
        assert_eq!(error_from(body).await, ("x".repeat(MAX_ERROR_BODY), false));
    }
}
