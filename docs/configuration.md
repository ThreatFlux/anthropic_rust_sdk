# Configuration and operations

This guide describes behavior implemented by the current `main` source.
Published releases can differ; select the matching crate version in the
[docs.rs version menu](https://docs.rs/crate/threatflux-anthropic-sdk). This
guide complements the type-level API documentation.

## Constructing a client

For applications, prefer `Client::from_env()` or `Client::try_new(config)` so
invalid configuration is returned as an error:

```rust
use std::time::Duration;
use threatflux_anthropic_sdk::{Client, Config, Result};

fn configured_client(api_key: &str) -> Result<Client> {
    let config = Config::new(api_key)?
        .with_timeout(Duration::from_secs(45))
        .with_max_retries(2)
        .with_user_agent("my-service/1.0");
    Client::try_new(config)
}
```

`Client::new(config)` panics when validation fails. `Config::default()` contains
a non-secret placeholder credential and is intended for local construction and
tests, not live requests.

## Environment variables

`Config::from_env()` loads a local `.env` file when present and then reads:

| Variable | Default | Behavior |
| --- | --- | --- |
| `ANTHROPIC_API_KEY` | Required | Standard API credential. Values beginning with `sk-ant-` are sent as `x-api-key`; other values, and OAuth tokens beginning with `sk-ant-oat01-`, are sent as a bearer token. |
| `ANTHROPIC_ADMIN_KEY` | Unset | Separate credential used for all calls made through `client.admin()?` and `client.compliance_review()`. Set an Admin API key, except for [two calls](#calls-that-need-another-admin-credential). |
| `ANTHROPIC_BASE_URL` | `https://api.anthropic.com` | Base origin. The client appends `/v1` and the resource path. |
| `ANTHROPIC_TIMEOUT` | `600` | Per-attempt timeout in seconds. For a stream, the longest wait between reads. Invalid numeric values fall back to the default. |
| `ANTHROPIC_MAX_RETRIES` | `3` | Additional attempts for eligible non-streaming failures. Invalid numeric values fall back to the default. |
| `ANTHROPIC_DEFAULT_MODEL` | `DEFAULT_MODEL` | Stored in `Config.default_model`; it is not injected automatically into an independently created `MessageBuilder`. |
| `ANTHROPIC_ENABLE_RATE_LIMITING` | `true` | Stored in `Config`; the core client does not currently wire this value into request dispatch. |
| `ANTHROPIC_RATE_LIMIT_RPS` | `50` | Stored in `Config`; the core client does not currently wire this value into request dispatch. |

### Calls that need another admin credential

Two calls use the admin key setting but do not take an Admin API key:

- `client.compliance_review().get_item(...)` needs a Compliance Access Key with
  the `read:compliance_review_items` scope. If the message was recorded with a user
  profile, also set the `anthropic-user-profile-id` header to the profile's ID,
  with `RequestOptions::with_header`. Listing and getting cases takes an Admin API
  key.
- `client.admin()?.google_data_controls().update(...)` needs an
  organization-scoped API key of a user or service account. An Admin API key gets
  a 403. This applies to `update` only.

Make a second client for them, with that key as its admin key:

```rust
use threatflux_anthropic_sdk::{models::compliance::ReviewItem, Client, Config, Result};

async fn flagged_item(api_key: &str, access_key: &str, item_id: &str) -> Result<ReviewItem> {
    let client = Client::try_new(Config::new(api_key)?.with_admin_key(access_key))?;
    client.compliance_review().get_item(item_id, None).await
}
```

### How values are read

The environment parser accepts any value Rust can parse for the numeric and
boolean fields. Validate deployment configuration before starting if silently
falling back would be undesirable.

The OAuth administration client does not use `Config` or a `.env` file. Its
constructors read other variables, and return an error when `ANTHROPIC_API_KEY`
or `ANTHROPIC_ADMIN_KEY` is set:

- `OAuthAdminClient::from_env()` needs `ANTHROPIC_AUTH_TOKEN` and accepts
  `ANTHROPIC_BASE_URL`.
- `FederationConfig::from_env()` needs `ANTHROPIC_ORGANIZATION_ID`,
  `ANTHROPIC_SERVICE_ACCOUNT_ID`, `ANTHROPIC_FEDERATION_RULE_ID` and one of
  `ANTHROPIC_IDENTITY_TOKEN` and `ANTHROPIC_IDENTITY_TOKEN_FILE`. It accepts
  `ANTHROPIC_WORKSPACE_ID`, and refuses `ANTHROPIC_AUTH_TOKEN` too.

## Model selection

`MessageBuilder::new()` starts with the crate's compile-time `DEFAULT_MODEL`,
Claude Haiku 5.5 (`claude-haiku-5-5`). Raise the model explicitly for
pipelines that need more capability, for example `models::SONNET_5_6` or
`models::OPUS_5_6`.

Claude Haiku 5.5, Sonnet 5 and later, Opus 4.7 and later, and every Fable and
Mythos model reject non-default `temperature`, `top_p` and `top_k` values.
`build_validated()` rejects explicit ones for those models; see
`config::models::supports_sampling_parameters`. Builder presets keep their
sampling values only for models that are known to accept them, retired ones
included, so a model ID that the SDK does not know gets none. The default
[API version](#api-version) has no sampling parameters for any model, so these
values are sent only under `2023-06-01`.

To make the environment-configured value effective, apply it explicitly:

```rust
use threatflux_anthropic_sdk::{AnthropicError, Client, MessageBuilder, MessageRequest};

fn request_from_config(client: &Client) -> Result<MessageRequest, AnthropicError> {
    MessageBuilder::new()
        .model(client.config().default_model.clone())
        .max_tokens(256)
        .user("Hello")
        .build_validated()
}
```

The constants in `config::models` are convenience snapshots. Model access and
retirement are service-side concerns, so accept model IDs through application
configuration when deployments need to change them without a rebuild.

`models::retirement_date` returns the date on which a catalog model was or will
be retired. The Models API reports the live state in `Model::lifecycle` and
`Model::retires_at`, and `client.models().list_by_lifecycle(...)` filters by it.

## API version

The SDK sends `anthropic-version: 2026-10-21`, the latest stable version, unless
the configuration names another. There is no environment variable for it. To stay
on the version before:

```rust
use threatflux_anthropic_sdk::{ApiVersion, Client, Config, Result};

fn client_for_older_version() -> Result<Client> {
    Client::try_new(Config::from_env()?.with_api_version(ApiVersion::V2023_06_01))
}
```

To use another version for one call, set the header in its options with
`with_header("anthropic-version", "2023-06-01")`. The local checks follow it.

Use `2023-06-01` for requests that depend on `temperature`, `top_p` or `top_k`. A
server behind a custom base URL has to know the version too: Amazon Bedrock has
`2026-10-21` only for Claude 4.7 and later models.

The local checks read the version as it is sent. Spaces and tabs around a
configured version or a custom header value are left out of the request.

A later `with_header` replaces an earlier one, whatever the case of the name. If
you fill `RequestOptions::headers` yourself, two entries that differ only in case
must have the same value. Otherwise the SDK refuses the request.

Version `2026-10-21` has no `temperature`, `top_p` or `top_k` for any model. It
also refuses document blocks directly in assistant messages and citations on text
blocks in user messages. The SDK returns `InvalidInput` for these, in Messages
and in batches, before it sends anything. Token counting checks the content only.
The sampling values of a builder preset are left out instead. An API key has a
`scope` in place of `workspace_id` in this version; `ApiKey::workspace()` reads
either.

`OAuthAdminClient` has the same default. It does not use `Config`, so set
`OAuthConfig::api_version` for another version.

## Per-request options

Individual resource request methods accept `Option<RequestOptions>`. Options
can override the timeout, disable retry, add headers, or opt into a beta
feature:

```rust
use std::time::Duration;
use threatflux_anthropic_sdk::{AnthropicError, Client, MessageRequest, RequestOptions};

async fn send_once(client: &Client, request: MessageRequest) -> Result<(), AnthropicError> {
    let options = RequestOptions::new()
        .with_timeout(Duration::from_secs(20))
        .no_retry()
        .with_beta_feature("feature-version-from-official-documentation");

    client.messages().create(request, Some(options)).await?;
    Ok(())
}
```

Custom headers are inserted after the SDK's standard headers and can replace
them. Do not accept arbitrary header names or values from untrusted callers.

`RequestOptions::with_workspace(id)` sets the `anthropic-workspace-id` header.
Only a credential that can act on several workspaces needs it.

Polling and convenience helpers can have a narrower signature. In particular,
message-batch `wait_for_completion` and managed-agent session
`wait_until_idle` call their underlying retrieval methods with `None`; callers
cannot use those helpers to override request options. Poll manually with
`retrieve` or `get` when per-request options are required.

## Retries and idempotency

Non-streaming `Client::request` and `Client::request_admin` calls retry:

- request, connection, and timeout errors reported by Reqwest;
- HTTP 408, 409 and 429 responses; and
- every HTTP 5xx response, 529 included.

An `x-should-retry` response header overrules this list in either direction.

`max_retries` counts attempts after the first request. The default of `3`
therefore allows four total attempts. When the response has a `retry-after-ms`
header, or else a `retry-after` header in seconds or as a date, the next attempt
waits that long, unless it is zero. Otherwise the wait starts at half a second,
doubles up to 8 seconds, and is shortened at random by up to a quarter.
The waits of one request add up to five minutes at most. If the next one would
go past that, the error is returned at once and `retry_after()` says how long the
service asked for. The request timeout applies to each attempt, so total
wall-clock time can exceed the configured timeout.

The retry path does not know whether a failed mutation was accepted by the
service. For creates, deletes, batch submissions, and other non-idempotent
operations, decide whether duplicate effects are acceptable. Use
`RequestOptions::no_retry()` when the application must make that decision
itself.

These calls are sent once, whatever `max_retries` says:

- uploads of files, skills and plugins, because their form cannot be replayed;
- downloads of files, skill versions, plugin versions, eligibility lists and batch
  results, also when the method returns the whole content;
- deletes through `client.skills()` and `client.skills_legacy()`; and
- streams. The SDK does not reconnect, resume, or replay a partly read stream.

To try a download again, call the method again.

## Rate limiting and concurrency

The crate exposes standalone rate-limiter utilities in `utils::rate_limit`, and
`Config` contains rate-limit fields. In the current source those fields are not
applied automatically by the core `Client`. Production callers should enforce
their own concurrency and throughput policy and still handle service-side 429
responses.

`Client::rate_limits()` returns what the latest response said about the limits,
errors included. Clones of a client share the value, and a response without
these headers leaves it as it is:

```rust
use threatflux_anthropic_sdk::Client;

fn input_tokens_left(client: &Client) -> Option<u64> {
    client.rate_limits()?.input_tokens.remaining
}
```

The windows are `requests`, `tokens` (the tightest token limit), `input_tokens`,
`output_tokens`, `priority_input_tokens` and `priority_output_tokens`. Each has an
optional `limit`, `remaining` and `reset`. `OAuthAdminClient` does not report
them.

## Timeouts and polling

- `Config.timeout` covers one HTTP attempt. The default is 10 minutes. A
  request that is not streamed must finish within it.
- On a streamed response (message streams, session event streams, batch results
  and file downloads) `Config.timeout` is the longest wait for the response head
  and for each read of the body. The stream itself can run for longer.
- `RequestOptions::with_timeout` is a deadline for the whole response, streamed
  or not. Use it to cap a stream.
- Batch `wait_for_completion` and session `wait_until_idle` accept their own
  polling interval and total polling timeout. The timeout also ends a status
  request that is under way and a long pause between two requests. With a timeout
  of zero they fail without a request, so use `retrieve` or `get` for one check.
- A polling timeout does not cancel the remote operation.
- Application shutdown should stop outstanding tasks and decide whether remote
  operations need explicit cancellation.

## Error handling

`AnthropicError` tells kinds of failure apart. A failed connection, an HTTP
timeout and an unreadable response body are `Http`, and every error status is
`Api`, 429 included. `Timeout` is for callbacks of the tool runner. Useful helpers
include:

- `status_code()` for an HTTP status when one is available;
- `request_id()`, the ID to quote when you ask Anthropic about a request;
- `error_code()`, a finer-grained code that some API errors have;
- `retry_after()`, the wait that the service asked for;
- `api_details()` for all of these and the raw `details` object;
- `is_retryable()` for the crate's local retry classification;
- `is_client_error()` and `is_server_error()` for API status families; and
- `with_context()` for variants whose message can be enriched.

An API error takes its type, message and details from the documented error body,
or from the same fields at the top level of the body. When the body has another
form, such as a page from a proxy, the whole body is the
message, so treat it as untrusted text in logs.

At most 64 KiB of an error body is read, for at most 10 seconds after its headers
arrive. If more was to come, the message ends with a note that says so. The
status, the request ID header and the retry headers are always there.

`AnthropicError` and its `Api` variant are non-exhaustive: add `..` to patterns
and a wildcard arm to matches.

Do not assume that `is_retryable()` makes an operation semantically safe to
repeat. That helper classifies the failure, not the endpoint.

## Authentication and secret handling

- Never commit `.env` files, credentials, authorization headers, or captured
  production payloads.
- The `Debug` output of `Config` leaves the keys out since 0.7. In 0.6.3 and
  earlier it includes them, so do not log a `Config` value there or expose it in
  panic/error telemetry.
- Keep the admin key separate from the standard API key and grant only the
  permissions the application requires.
- Custom tracing subscribers and HTTP diagnostics must redact secrets and
  sensitive prompt, response, file, and tool data.
- Rotate a credential immediately if it appears in source control, logs, test
  fixtures, shell history, or a pull request.
- Credentials in Managed Agents requests, tunnel tokens and enrollment links are
  `SecretString` values. `Debug` prints a placeholder for them;
  `expose_secret()` returns the value.

## Proxies and custom base URLs

`ANTHROPIC_BASE_URL` is useful for a trusted API-compatible gateway or test
server. The SDK sends the configured credential to that host and appends `/v1`,
so:

- configure the origin or gateway prefix expected before `/v1`;
- require HTTPS outside controlled local tests;
- do not let an untrusted tenant choose the base URL;
- let it answer without a redirect to another host, port or scheme, which the SDK
  does not follow, so that the credential goes nowhere else; and
- verify the gateway's logging, retention, certificate, and forwarding policy.

This client targets the Anthropic HTTP shape. A base URL alone does not add the
authentication or request transformations required by a different provider.

## TLS backends

The default `native-tls` feature uses the platform-native backend. To add the
crate with Rustls only:

```bash
cargo add threatflux-anthropic-sdk --no-default-features --features rustls-tls
```

Build and test the chosen feature set on every target platform used in
production.

## Beta and preview headers

`RequestOptions` includes named helpers for several beta surfaces and a generic
`with_beta_feature` escape hatch. Beta version strings can change. Copy them
from current official documentation, keep their use close to the endpoint call,
and test response deserialization before rollout. The API answers an unknown beta
name with a 400.

`client::beta_headers` has the names the SDK knows. Clients for beta endpoints
add the name that their endpoint needs, so options are mostly for Messages betas
and for names of your own. Three reads need one from you too:
`Workspace::inference_data_privacy` needs `ENTERPRISE_FRONTIER_SAFEGUARDS`, all of
`UserProfile::policy_attestations` needs `EFS_ATTESTATION`, and the files of a
session need `with_managed_agents()`. Memory stores accept only their own beta header: do
not add `with_managed_agents()` to those calls.

The source also contains clients labeled beta or research preview. Treat their
types as less stable than core resource types even when Rust's semantic version
rules would otherwise allow an upgrade.

## Live-test safety

The `real_api_tests` Cargo feature together with `RUN_REAL_API_TESTS=true` enables
calls to the live service. Some other tests in this repository call it whenever
`ANTHROPIC_API_KEY` is set. Before running them:

1. Use a dedicated, least-privilege test credential.
2. Confirm the selected model and account limits.
3. Remove production data from fixtures.
4. Expect usage and possible charges.
5. Revoke or rotate the credential after accidental exposure.
