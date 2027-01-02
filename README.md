# Anthropic Rust SDK

[![CI](https://github.com/ThreatFlux/anthropic_rust_sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/ThreatFlux/anthropic_rust_sdk/actions/workflows/ci.yml)
[![Documentation](https://docs.rs/threatflux-anthropic-sdk/badge.svg)](https://docs.rs/threatflux-anthropic-sdk)
[![Crates.io](https://img.shields.io/crates/v/threatflux-anthropic-sdk.svg)](https://crates.io/crates/threatflux-anthropic-sdk)
[![MSRV](https://img.shields.io/badge/MSRV-1.99.0-blue.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/crates/l/threatflux-anthropic-sdk.svg)](LICENSE)
[![Dependencies](https://deps.rs/repo/github/ThreatFlux/anthropic_rust_sdk/status.svg)](https://deps.rs/repo/github/ThreatFlux/anthropic_rust_sdk)

An async, typed Rust client for the Anthropic API, with Messages, streaming,
token counting, batches, files, models, skills, administration and analytics,
Managed Agents, and selected beta and research-preview surfaces.

This is an **unofficial, community-maintained SDK**. It is not developed,
endorsed, or supported by Anthropic. The documentation in this repository
describes the `main` branch; the [crates.io release](https://crates.io/crates/threatflux-anthropic-sdk)
can differ. Anthropic's [API documentation](https://platform.claude.com/docs/en/api/overview)
is authoritative for service behavior and availability.

## Contents

- [Why use it](#why-use-it)
- [Requirements](#requirements)
- [Installation](#installation)
- [Quickstart](#quickstart)
- [Cargo features](#cargo-features)
- [API surface](#api-surface)
- [Configuration](#configuration)
- [Models and beta features](#models-and-beta-features)
- [Administration and analytics](#administration-and-analytics)
- [Examples](#examples)
- [Errors](#errors)
- [Rate limits](#rate-limits)
- [Upgrading](#upgrading)
- [Documentation](#documentation)
- [Development](#development)
- [Security](#security)
- [Support and license](#support-and-license)

## Why use it

- Async-first API built on Tokio and Reqwest.
- Typed request, response, error, and SSE event models.
- Fluent builders for messages and batch workloads.
- Configurable timeouts, retries, base URL, and TLS backend.
- Source-level clients for core, administrative, and selected preview APIs.
- Compile-checked examples and rustdoc with warnings denied in CI.

## Requirements

- Rust 1.99.0 or newer (the minimum supported Rust version, or MSRV).
- An Anthropic API key for live requests.
- An Anthropic Admin API key for key-based administration, or an eligible
  `org:admin` bearer credential for the OAuth-only resources.

## Installation

Add the latest published crates.io release and a Tokio runtime:

```bash
cargo add threatflux-anthropic-sdk
cargo add tokio --features macros,rt-multi-thread
```

The Cargo package name uses hyphens; Rust imports use underscores:
`threatflux_anthropic_sdk`. The `anthropic-rust-sdk` crate on crates.io is a
different project.

To test unreleased `main` code, use a Git dependency explicitly:

```toml
[dependencies]
threatflux-anthropic-sdk = { git = "https://github.com/ThreatFlux/anthropic_rust_sdk", branch = "main" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Do not use the Git form when reproducible crates.io releases are required.

### Release artifacts

Each [GitHub release](https://github.com/ThreatFlux/anthropic_rust_sdk/releases)
attaches the `test_api` helper binary for Linux, macOS and Windows with SHA-256
checksums, the `.crate` file and a CycloneDX SBOM. The helper image
`ghcr.io/threatflux/anthropic-rust-sdk` is published for `linux/amd64` and
`linux/arm64`. `test_api`, also the default command of the image, sends one short
message with your `ANTHROPIC_API_KEY`, which your account is charged for. Without a
key it sends nothing. It exits 1 when the key is missing or the request fails. The
release workflow signs the image with a
keyless cosign signature and records GitHub build provenance attestations for
the image and the release files. Verify them with:

```bash
gh attestation verify threatflux-anthropic-sdk-linux-amd64.tar.gz --repo ThreatFlux/anthropic_rust_sdk
gh attestation verify oci://ghcr.io/threatflux/anthropic-rust-sdk:<version> --repo ThreatFlux/anthropic_rust_sdk
cosign verify ghcr.io/threatflux/anthropic-rust-sdk:<version> \
  --certificate-identity-regexp '^https://github\.com/ThreatFlux/anthropic_rust_sdk/\.github/workflows/release\.yml@' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

## Quickstart

Create an API key in the [Anthropic Console](https://platform.claude.com/settings/keys),
then expose it to the process. Model availability changes independently of this
crate, so the example allows an environment override:

```bash
export ANTHROPIC_API_KEY="your-api-key"
export ANTHROPIC_MODEL="model-id-available-to-your-account" # optional
```

The following program is a complete `src/main.rs` for a consuming binary crate.
It is mirrored by `examples/quickstart.rs` and compiled in CI on the MSRV and
stable Rust.

<!-- BEGIN QUICKSTART -->

```rust
use threatflux_anthropic_sdk::{Client, MessageBuilder, DEFAULT_MODEL};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let model = std::env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_owned());

    let request = MessageBuilder::new()
        .model(model)
        .max_tokens(256)
        .user("Explain Rust ownership in one short paragraph.")
        .build_validated()?;

    let response = client.messages().create(request, None).await?;
    println!("{}", response.text());

    Ok(())
}
```

<!-- END QUICKSTART -->

In a consuming crate, save the program as `src/main.rs` and run:

```bash
cargo run
```

In a clone of this repository, run the mirrored example with
`cargo run --example quickstart`.

`Client::from_env()` also reads a local `.env` file through `dotenvy`. Keep
that file out of version control and prefer a secrets manager in deployed
environments.

## Cargo features

Choose one TLS backend. The default build uses the platform-native TLS stack.

<!-- BEGIN CARGO FEATURES -->

| Feature | Default | Purpose |
| --- | --- | --- |
| `default` | Yes | Enables the `native-tls` feature. |
| `native-tls` | Yes | Enables Reqwest's platform-native TLS backend. |
| `vendored-native-tls` | No | Builds OpenSSL from source for native TLS; used by the helper image. |
| `rustls-tls` | No | Enables Reqwest's Rustls TLS backend. Disable default features when selecting only Rustls. |
| `real_api_tests` | No | Compiles opt-in tests that can call the live Anthropic API and incur usage. |

<!-- END CARGO FEATURES -->

For a Rustls-only dependency:

```bash
cargo add threatflux-anthropic-sdk --no-default-features --features rustls-tls
```

## API surface

The table describes clients present in this source tree. It is not a promise of
complete parity with every current API field or endpoint. See the
[detailed coverage notes](docs/api-coverage.md) before adopting a less common
surface.

| Surface | Source-level support | Entry point |
| --- | --- | --- |
| Messages | Create messages, stream SSE events, and count input tokens | `client.messages()` |
| Tool runner | Run registered tools in a bounded loop, slow ones in the background | `tool_runner::ToolRunner` |
| Models | List, retrieve, and filter models, by lifecycle too | `client.models()` |
| Message batches | Create, retrieve, list, cancel, delete, fetch results, and poll | `client.message_batches()` |
| Files | Upload, list, retrieve, download, and delete | `client.files()` |
| Skills | Skill and version lifecycle, and `download_version` for a version's files as a zip archive | `client.skills_current()` |
| Skills, dated beta schema | The same calls with the older response shapes | `client.skills()` |
| Managed Agents (beta) | Agents, environments and their work queue, sessions, events, resources, threads, vaults, credentials, memory stores, and deployments | `client.agents()`, `client.sessions()`, and others |
| User Profiles | Profiles, action links, eligibility lists, and Google data controls | `client.user_profiles()` |
| Dreams and MCP Tunnels (research preview) | Dream lifecycle; tunnels, tokens and certificates | `client.dreams()`, `client.tunnels()` |
| Administration | Users, invites, workspaces and members, API keys, and usage and cost reports | `client.admin()?` |
| Organization and analytics | Activity, usage and cost; spend and rate limits; RBAC; connectors, plugins and other settings | `client.admin()?` |
| Compliance review | Flagged cases, notices and items | `client.compliance_review()` |
| OAuth administration | Service accounts, federation issuers and rules | `OAuthAdminClient` |
| Text completions | A legacy completion client; Anthropic has retired its models | `client.completions()` |

Availability of beta and research-preview surfaces can depend on the account,
and their schemas may change. The clients for Managed Agents, Dreams, Tunnels
and the organization endpoints add the beta header that each endpoint needs.
Messages betas are chosen through `RequestOptions`.

Request and response types were tested against the examples in the published API
reference, with a mock server. That is not a test against the live service.

## Configuration

`Client::from_env()` recognizes these variables:

| Variable | Default | Meaning |
| --- | --- | --- |
| `ANTHROPIC_API_KEY` | Required | Standard API credential. |
| `ANTHROPIC_ADMIN_KEY` | Unset | Admin API key used by `client.admin()?` and `client.compliance_review()`. [Two calls need another key](docs/configuration.md#calls-that-need-another-admin-credential). |
| `ANTHROPIC_BASE_URL` | `https://api.anthropic.com` | API origin or compatible proxy base; the SDK appends `/v1`. |
| `ANTHROPIC_TIMEOUT` | `600` | Per-attempt request timeout in seconds. For a stream, the longest wait between reads. |
| `ANTHROPIC_MAX_RETRIES` | `3` | Retry attempts after the initial non-streaming request. |
| `ANTHROPIC_DEFAULT_MODEL` | SDK default | Stored in `Config.default_model`; pass it to a builder to apply the override. |
| `ANTHROPIC_ENABLE_RATE_LIMITING` | `true` | Stored rate-limiter setting; see the operational caveat below. |
| `ANTHROPIC_RATE_LIMIT_RPS` | `50` | Stored requests-per-second setting; see the operational caveat below. |

Programmatic configuration is available through `Config`:

```rust
use std::time::Duration;
use threatflux_anthropic_sdk::{Client, Config, Result};

fn configured_client(api_key: &str) -> Result<Client> {
    let config = Config::new(api_key)?
        .with_timeout(Duration::from_secs(30))
        .with_max_retries(2);
    Client::try_new(config)
}
```

Important current behavior:

- Non-streaming calls retry connection/request failures, timeouts, HTTP 408,
  409 and 429, and every 5xx response. `max_retries = 3` permits up to four
  attempts. The `x-should-retry`, `retry-after-ms` and `retry-after` response
  headers take precedence. Uploads and downloads, such as `files().upload(...)`
  and `files().download(...)`, are sent once.
- The timeout of 10 minutes covers one attempt. On a stream it is the longest
  wait between reads, so a long stream is not cut off.
- Streaming requests are not automatically retried or resumed.
- `RequestOptions::no_retry()` disables retries for one non-streaming call.
- Retries can duplicate a non-idempotent operation if the server accepted a
  request before the client observed a failure. Choose retry settings with the
  endpoint's semantics in mind.
- The rate-limiter types in `utils::rate_limit` and the related `Config` fields
  are not automatically applied by `Client` in the current source. Enforce
  application-level concurrency or rate limits where required.
- `MessageBuilder` initializes from the crate's `DEFAULT_MODEL`. To use
  `ANTHROPIC_DEFAULT_MODEL`, pass `client.config().default_model.clone()` to
  `.model(...)`.

See [configuration and operations](docs/configuration.md) for request options,
errors, retries, preview headers, proxy considerations, and production safety.

## Models and beta features

Model IDs are strings. `config::models` provides convenience constants, but
the service catalog can change between crate releases. Check Anthropic's
[models documentation](https://platform.claude.com/docs/en/about-claude/models/overview)
and use a model available to your account.

`DEFAULT_MODEL` is Claude Haiku 5.5, the fastest and lowest-cost current
model. Use it for agents and high-volume work, and raise the model explicitly
only in pipelines that need more capability:

| Constant | Model ID | Context | Max output |
| --- | --- | --- | --- |
| `models::HAIKU_5_5` (default) | `claude-haiku-5-5` | 1M | 128K |
| `models::SONNET_5_6` | `claude-sonnet-5-6` | 1M | 128K |
| `models::OPUS_5_6` | `claude-opus-5-6` | 1M | 128K |
| `models::FABLE_5_2` | `claude-fable-5-2` | 1M | 128K |
| `models::SONNET_5_5` | `claude-sonnet-5-5` | 1M | 128K |
| `models::OPUS_5_5` | `claude-opus-5-5` | 1M | 128K |
| `models::FABLE_5_1` | `claude-fable-5-1` | 1M | 128K |

Older constants such as `SONNET_4_6` and `HAIKU_4_5` remain available.
`OPUS_4_5` is deprecated and retires on 2027-01-22. `SONNET_4_5` and `OPUS_4_1`
are retired; `models::retirement_date` gives the dates.
`models::context_window` and `models::max_output_tokens` return these
documented limits; the Models API reports live values and each model's
`lifecycle`.

These models reject non-default `temperature`, `top_p` and `top_k` values with
a 400 error, and the default [API version](#api-version) has no such parameters
for any model. The `creative()`, `analytical()`, `code_generation()` and
`conversational()` presets send their sampling values only under `2023-06-01`, to
models known to accept them. `build_validated()` rejects explicit sampling values
for models that refuse them (`models::supports_sampling_parameters`). Haiku 5.5 runs adaptive thinking by
default, rejects `budget_tokens` and assistant prefill, and defaults to
`medium` effort. Opus 5.6 and Sonnet 5.6 always use adaptive thinking and reject
a forced tool choice and assistant prefill.

Beta headers for Messages are explicit through `RequestOptions`, for example to
let the API keep the conversation:

```rust
use threatflux_anthropic_sdk::{
    AnthropicError, Client, MessageRequest, RequestOptions, ThreadConfig,
};

async fn start_thread(client: &Client) -> Result<String, AnthropicError> {
    let request = MessageRequest::new()
        .max_tokens(1024)
        .add_user_message("Hello")
        .thread(ThreadConfig::Create);
    let options = RequestOptions::new().with_message_threads();
    let message = client.messages().create(request, Some(options)).await?;
    Ok(message.id) // Pass it to `ThreadConfig::after` to continue.
}
```

`client::beta_headers` holds the names. Files, Skills, structured outputs,
`effort` and prompt caching need no beta header, with one exception: listing the
files of a session with `scope_id` needs `with_managed_agents()`. Set a parameter
that the SDK does not model with `MessageRequest::with_extra`.

### API version

The SDK sends `anthropic-version: 2026-10-21` by default, the latest stable
version of the API. Choose `2023-06-01` with `ApiVersion`:

```rust
use threatflux_anthropic_sdk::{ApiVersion, Client, Config, Result};

fn client_for_older_version(api_key: &str) -> Result<Client> {
    Client::try_new(Config::new(api_key)?.with_api_version(ApiVersion::V2023_06_01))
}
```

You need the older version to set `temperature`, `top_p` or `top_k`, and for
Claude 4.6 and earlier on Amazon Bedrock. `2026-10-21` has no sampling parameters,
and it refuses document blocks directly in assistant messages and citations on
user text. The SDK returns `InvalidInput` for these before it sends the request.
An API key has `scope` in place of `workspace_id`; `ApiKey::workspace()` reads
either.

`OAuthAdminClient` has the same default. Set `OAuthConfig::api_version` to change
it. The [0.8 migration guide](docs/migration-0.8.md) covers the move from
`2023-06-01`.

### Toolsets

A toolset is one entry that stands for a family of tools and has no name of its
own. Every server of the MCP connector needs one:

```rust
use serde_json::json;
use threatflux_anthropic_sdk::{MessageRequest, RequestOptions, Tool};

fn calendar_request() -> (MessageRequest, RequestOptions) {
    let request = MessageRequest::new()
        .max_tokens(1024)
        .add_user_message("What is on my calendar today?")
        .add_mcp_server(json!({
            "type": "url", "name": "calendar", "url": "https://mcp.example.com"
        }))
        .add_tool(Tool::mcp_toolset("calendar"));
    (request, RequestOptions::new().with_mcp_client())
}
```

`Tool::computer_toolset()` and `Tool::browser_toolset()` declare computer and
browser use. `Tool::with_config` sets `configs` or `default_config`.

### Tools that run in the background

The tool runner can answer a slow call at once and send the result in a later
turn:

```rust
use serde_json::json;
use std::time::Duration;
use threatflux_anthropic_sdk::{
    models::{Tool, ToolResultContent},
    tool_runner::{ToolRegistry, ToolRunner, ToolRunnerOptions},
    Client, Result,
};

fn runner(client: Client) -> Result<ToolRunner> {
    let mut registry = ToolRegistry::new();
    registry.register(
        Tool::new("run_tests", "Run the tests", json!({"type": "object"})),
        |_input| Ok(()),
        |_input| async { Ok(ToolResultContent::Text("All tests passed".into())) },
    )?;
    registry.run_in_background("run_tests")?;

    let mut options = ToolRunnerOptions::default();
    options.call_timeout = Duration::from_secs(600); // 30 seconds by default
    options.overall_timeout = Duration::from_secs(1800); // 5 minutes by default
    options.max_parallel_calls = 4; // 1 by default
    ToolRunner::new(client, registry, options)
}
```

- The runner adds the `wait` tool to the request and answers its calls.
- Raise both timeouts above the time that the tool takes. Allow at least two
  parallel calls and leave parallel tool use on in the tool choice, or no other
  tool runs meanwhile.
- The model must support async tools; not every model does.
- Nothing is approved for you. Check a risky call in
  `ToolRunner::with_execution_hook`, which runs before the callbacks of a turn.

## Administration and analytics

`client.admin()?` uses `ANTHROPIC_ADMIN_KEY`. Next to users, workspaces and API
keys it has clients for the organization's analytics and settings:

```rust
use threatflux_anthropic_sdk::{
    models::organization::AnalyticsSummaryListParams, Client, Date, Result,
};

async fn daily_users(client: &Client, since: Date) -> Result<()> {
    let params = AnalyticsSummaryListParams::new(since);
    let page = client.admin()?.analytics().summaries(params, None).await?;
    for day in page.data {
        println!("{}: {} users", day.starting_at, day.daily_active_user_count);
    }
    Ok(())
}
```

- `analytics()` reports activity by user, project, skill, connector and plugin,
  and usage and cost. Amounts are decimal strings in cents.
- `spend_limits()`, `rate_limits()` and `workspace_rate_limits(id)` cover limits.
- `rbac_groups()`, `rbac_roles()`, `connectors()`, `plugins()`,
  `webhook_endpoints()` and others cover settings. The
  [coverage page](docs/api-coverage.md#organization-and-analytics) has the list.

The types are in `models::organization`. Several of these endpoints are in beta,
and the service decides whether an organization can use them. A credential that
can act on several workspaces picks one with `RequestOptions::with_workspace(id)`.

## Examples

All examples require `ANTHROPIC_API_KEY` at runtime unless noted otherwise.

| Example | Demonstrates | Command |
| --- | --- | --- |
| [`quickstart.rs`](examples/quickstart.rs) | Minimal message request | `cargo run --example quickstart` |
| [`basic_message.rs`](examples/basic_message.rs) | Messages, conversations, presets, and token counting | `cargo run --example basic_message` |
| [`streaming_message.rs`](examples/streaming_message.rs) | SSE events and collection helpers | `cargo run --example streaming_message` |
| [`batch_processing.rs`](examples/batch_processing.rs) | Batch creation, polling, results, and cancellation | `cargo run --example batch_processing` |
| [`claude_4_features.rs`](examples/claude_4_features.rs) | Thinking, caching, tools, structured output, and beta options | `cargo run --example claude_4_features` |
| [`token_usage_tracker.rs`](examples/token_usage_tracker.rs) | Local token accounting sample | `cargo run --example token_usage_tracker` |
| [`current_resources.rs`](examples/current_resources.rs) | Current Skills, file paging, and incremental batch results | `cargo run --example current_resources` |
| [`managed_agent_session.rs`](examples/managed_agent_session.rs) | A Managed Agents session that streams events; needs an agent and an environment | `cargo run --example managed_agent_session` |
| [`analytics_cost_report.rs`](examples/analytics_cost_report.rs) | Cost of the last week by product; also needs `ANTHROPIC_ADMIN_KEY` | `cargo run --example analytics_cost_report` |
| [`oauth_admin.rs`](examples/oauth_admin.rs) | Service accounts and federation; needs only `ANTHROPIC_AUTH_TOKEN`, with the API and admin key variables unset | `cargo run --example oauth_admin` |
| [`sdk_migration.rs`](examples/sdk_migration.rs) | Replay and counting after the 0.4 migration; needs no key | `cargo run --example sdk_migration` |

Pricing embedded in an example is illustrative, not a billing authority. Check
Anthropic's current pricing before using it for cost reporting.

## Errors

API operations return `threatflux_anthropic_sdk::Result<T>`, whose error type is
`AnthropicError`. Match specific variants when behavior differs by failure
class, and use `status_code()` or `is_retryable()` when appropriate:

```rust
use threatflux_anthropic_sdk::{AnthropicError, Client, MessageRequest};

async fn send(client: &Client, request: MessageRequest) -> Result<(), AnthropicError> {
    match client.messages().create(request, None).await {
        Ok(message) => println!("{}", message.text()),
        Err(error @ AnthropicError::Api { status: 429, .. }) => {
            eprintln!("rate limited, retry after {:?}", error.retry_after());
        }
        Err(error) => {
            eprintln!("request {:?} failed: {error}", error.request_id());
            return Err(error);
        }
    }
    Ok(())
}
```

`error_code()` returns the finer-grained code that some errors have, and
`api_details()` returns all of it, with the raw `details` object. Retries follow
the service's advice; when it asks for a wait that would take the total past five
minutes, the error is returned at once. `AnthropicError` and its `Api` variant
are non-exhaustive, so patterns need `..` and matches a wildcard arm.

## Rate limits

`Client::rate_limits()` returns the limits that the latest response reported.
Clones of a client share the value:

```rust
use threatflux_anthropic_sdk::Client;

fn requests_left(client: &Client) -> Option<u64> {
    client.rate_limits()?.requests.remaining
}
```

There is a window for requests, for input and output tokens, for the tightest
token limit, and for Priority Tier tokens. Each has `limit`, `remaining` and
`reset`, all optional. The SDK reports these numbers and does not slow down by
itself.

## Upgrading

Until 1.0, a new minor version can break the public API:

| To version | What changes | Guide |
| --- | --- | --- |
| 0.8 | The default API version is `2026-10-21`, which has no `temperature`, `top_p` or `top_k`. One line keeps `2023-06-01` | [Migrating to 0.8](docs/migration-0.8.md) |
| 0.7 | Managed Agents, User Profiles, Dreams and Tunnels types are rebuilt; errors, timeouts and retries behave differently. A few changes still compile | [Migrating to 0.7](docs/migration-0.7.md) |
| 0.6 | Timestamps and dates use Jiff in place of chrono | [Migrating to 0.6](docs/migration-0.6.md) |
| 0.5 | `DEFAULT_MODEL` is Claude Haiku 5.5 instead of Claude Sonnet 4.6. Set the model where a pipeline needs a more capable one | [Models](#models-and-beta-features) |
| 0.4 | Content, stream, Files, Skills and model types change. 0.4.0 is not on crates.io; the first published version is 0.4.1 | [Migrating to 0.4](docs/migration-0.4.md) |

## Documentation

- [API documentation](https://docs.rs/threatflux-anthropic-sdk)
- [API coverage and maturity](docs/api-coverage.md)
- [Configuration and operations](docs/configuration.md)
- [Changelog](CHANGELOG.md)
- [Contributing guide](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Official Anthropic API documentation](https://platform.claude.com/docs/en/api/overview)

## Development

The fast, credential-free validation path is:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --test unit_suite
python3 scripts/check_docs.py
```

[rust-toolchain.toml](rust-toolchain.toml) selects the development toolchain,
which is newer than the MSRV.

Some other tests call the live API when `ANTHROPIC_API_KEY` is set, and can incur
usage. See [CONTRIBUTING.md](CONTRIBUTING.md)
for the complete workflow and release process.

## Security

Never commit API keys, admin keys, captured authorization headers, or unredacted
customer prompts and responses. A custom `ANTHROPIC_BASE_URL` receives the
configured credential, so use only a trusted endpoint. Report vulnerabilities
privately according to [SECURITY.md](SECURITY.md).

## Support and license

Use [GitHub Issues](https://github.com/ThreatFlux/anthropic_rust_sdk/issues) for
reproducible SDK bugs and feature requests. Use Anthropic's support channels for
account, billing, model-access, and service-availability questions.

This project is available under the [MIT License](LICENSE).
