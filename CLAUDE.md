# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`threatflux-anthropic-sdk` is an unofficial Rust SDK for the Anthropic API, with async support, streaming, and clients for Messages, Models, Batches, Files, Skills, Managed Agents, User Profiles, administration, analytics and selected previews. `docs/api-coverage.md` lists what is covered and what is not.

## Common Development Commands

### Build and Test
```bash
# Build the project
cargo build

# Run all tests. Unset ANTHROPIC_API_KEY and ANTHROPIC_ADMIN_KEY first: some tests
# in integration_suite and e2e_test call the live API whenever a key is set.
cargo test --all-features

# Run the tests inside the library only
cargo test --lib

# Run the real API tests (requires ANTHROPIC_API_KEY; skipped without the variable)
RUN_REAL_API_TESTS=true cargo test --features real_api_tests --test real_api_suite

# Run a specific test
cargo test test_name -- --nocapture

# Build release version
cargo build --release

# Check code without building
cargo check
```

### Code Quality
```bash
# Mirror of .github/workflows/ci.yml; run before a commit
make ci

# Format code
cargo fmt

# Run clippy linter
cargo clippy --all-targets --all-features -- -D warnings

# Check the README, quickstart and local links
python3 scripts/check_docs.py

# Check for security vulnerabilities
cargo audit

# Generate documentation
cargo doc --open
```

### Running Examples
```bash
# Requires ANTHROPIC_API_KEY environment variable
cargo run --example quickstart
cargo run --example basic_message
cargo run --example streaming_message
cargo run --example batch_processing
cargo run --example claude_4_features
cargo run --example token_usage_tracker
cargo run --example current_resources

# Also requires ANTHROPIC_AGENT_ID and ANTHROPIC_ENVIRONMENT_ID
cargo run --example managed_agent_session

# Also requires ANTHROPIC_ADMIN_KEY
cargo run --example analytics_cost_report

# Requires only ANTHROPIC_AUTH_TOKEN, with the API and admin key variables unset
cargo run --example oauth_admin

# Requires no key
cargo run --example sdk_migration
```

## Architecture Overview

### Core Components

**Client (`src/client.rs`)**: Central entry point that manages API communication, authentication, and provides access to all API endpoints. Uses builder pattern for configuration.

**API Modules (`src/api/`)**: Each API endpoint has its own module:
- `messages.rs`: Message creation and streaming
- `models.rs`: Model information and listing
- `message_batches.rs`: Batch processing operations
- `files.rs`: File upload/download management
- `skills.rs`: Current and legacy Skills clients
- `managed_agents/`: Agents, environments, sessions, vaults, memory stores, deployments
- `user_profiles.rs`, `dreams.rs`, `tunnels.rs`
- `admin/`: Organization, workspace, API key, and usage management
- `organization/`: Analytics, limits, RBAC, connectors, plugins and other organization settings, reached through `client.admin()`
- `compliance.rs`: Compliance review
- `resource.rs`: What the newer groups share: authentication, beta headers, encoded paths and queries, paging

**Builders (`src/builders/`)**: Fluent interfaces for constructing requests:
- `MessageBuilder`: Constructs message requests with presets (creative, analytical, code_generation)
- `BatchBuilder`: Builds batch processing requests

**Models (`src/models/`)**: Strongly typed request/response structures matching Anthropic's API schema. New types use the macros in `src/models/macros.rs`: `open_string_enum!`, `open_tagged_enum!`, `request_struct!` and `response_struct!`. They keep unknown values and kinds, and structs keep unknown fields in `extra`. A known kind with wrong fields is an error.

**Tool runner (`src/tool_runner/`)**: Optional bounded loop over registered tools, including background tools

**OAuth (`src/oauth/`)**: Bearer-only administration client and federation token provider

**Streaming (`src/streaming/`)**: Server-Sent Events parsing and async stream handling for real-time responses

**Utils (`src/utils/`)**: Cross-cutting concerns:
- `retry.rs`: Exponential backoff retry logic that follows `retry-after` and `x-should-retry`
- `rate_limit.rs`: Governor-based rate limiter that callers can use themselves; `Client` does not apply it
- `http.rs`: HTTP client utilities and the reported `RateLimits`

### Key Design Patterns

- **Builder Pattern**: All complex requests use builders for ergonomic API
- **Error Propagation**: Custom error types with thiserror for comprehensive error handling
- **Async-First**: Built on tokio with futures for all I/O operations
- **Rate Limits**: `Client::rate_limits()` reports what the latest response said; nothing is throttled automatically
- **Automatic Retries**: Exponential backoff for transient failures of requests that are not streamed; only the number of retries is configurable

## API Authentication

The SDK expects API keys via environment variables:
- `ANTHROPIC_API_KEY`: Required for standard API operations
- `ANTHROPIC_ADMIN_KEY`: Required for `client.admin()` and `client.compliance_review()`
- `ANTHROPIC_AUTH_TOKEN`: Read by `OAuthAdminClient::from_env()` only

Keys can be loaded from `.env` file or environment.

## Testing Strategy

- **Unit Tests**: Mock HTTP responses using mockito/wiremock
- **Integration Tests**: Test against mock servers
- **Real API Tests**: Optional tests against live API (feature-gated with `real_api_tests`, and skipped unless `RUN_REAL_API_TESTS=true`)
- **Reference Tests**: `tests/reference_test.rs` plays the examples of the published API reference, stored in `tests/fixtures/reference/`, and checks the request and that the types read the whole response
- Test files follow the pattern: `tests/unit/*_test.rs`, `tests/integration/*_test.rs`

## Model Constants

Model identifiers are available in `src/config.rs` (`config::models`):
- Current: `HAIKU_5_5`, `SONNET_5_6`, `OPUS_5_6`, `SONNET_5_5`, `OPUS_5_5`, `FABLE_5_2`, `MYTHOS_5_2`, `FABLE_5_1`, `MYTHOS_5_1`, `FABLE_5`, `MYTHOS_5`, `OPUS_5`, `SONNET_5`, `OPUS_4_8`, `OPUS_4_7`, `OPUS_4_6`, `SONNET_4_6`, `HAIKU_4_5`
- Deprecated (still served, retires 2027-01-22): `OPUS_4_5`
- Retired (`#[deprecated]`, return 404): `SONNET_4_5`, `OPUS_4_1`, `OPUS_4`, `SONNET_4`, `SONNET_3_7`, `HAIKU_3_5`, `SONNET_3_5`, `OPUS_3`
- `DEFAULT_MODEL` is `claude-haiku-5-5` (Haiku 5.5 for agents; pipelines raise the model
  explicitly). Use adaptive thinking (`adaptive_thinking()`) and the `effort` parameter on
  current models — `budget_tokens` 400s on Haiku 5.5, Opus 4.7+ and Fable 5+.
- Haiku 5.5, Sonnet 5+, Opus 4.7+ and Fable/Mythos reject non-default `temperature`/`top_p`/
  `top_k` (`models::supports_sampling_parameters`). Presets keep them only for models that are
  known to accept them, so unknown IDs get none.
- Opus 5.5+, Sonnet 5.5+ and Fable/Mythos 5.1+ reject a forced tool choice and assistant prefill.
- `models::retirement_date` holds the retirement dates.

The API version is `2026-10-21` (`API_VERSION`, `ApiVersion::default()`) unless
`Config::with_api_version`, `OAuthConfig::api_version` or the `anthropic-version` header of a
request's `RequestOptions` selects another. Under `2026-10-21` no model takes sampling parameters:
the client leaves out the ones of a preset (`MessageRequest::preset_sampling`) and refuses
explicit ones.

Beta API modules are Managed Agents, Dreams, MCP Tunnels and several of the organization clients.
They add their own beta header. User Profiles needs none, except for eligibility lists, policy
attestations and Google data controls, where the client adds it.

## Error Handling

The SDK uses a comprehensive error enum (`src/error.rs`):
- `AnthropicError::Http`: Network/HTTP errors
- `AnthropicError::Json`: Serialization errors
- `AnthropicError::Api`: Every error response of the API, 429 and 401 included, with status, type, message and `details` (request ID, error code, retry advice)
- `AnthropicError::RateLimit`: For callers that throttle locally; a 429 of the API is an `Api` error
- `AnthropicError::Auth`: Missing or unusable credentials, found locally

The enum and its `Api` variant are non-exhaustive. Turn an HTTP response into an error with
`utils::http::error_for_status`, not by hand.

## Streaming Implementation

Message streaming uses Server-Sent Events:
1. Call `client.messages().create_stream(...)`, which sets the `stream` flag
2. Parse SSE events in `event_parser.rs`
3. Convert to typed `StreamEvent` enum
4. Expose as async Stream

## Dependency Management

Core dependencies (Cargo.toml):
- `reqwest`: HTTP client with TLS support
- `tokio`: Async runtime
- `serde`/`serde_json`: JSON serialization
- `governor`: The optional rate limiter
- `jiff`: Timestamps and dates
- `futures`/`tokio-stream`: Stream utilities

---

# Codacy Rules
Configuration for AI behavior when interacting with Codacy's MCP Server

## using any tool that accepts the arguments: `provider`, `organization`, or `repository`
- Use `git remote -v` to determine the correct values dynamically
- Extract provider, organization, and repository from the git remote URL
- Provider mapping:
  - GitHub repositories: provider = "gh"
  - Bitbucket repositories: provider = "bb"
  - GitLab repositories: provider = "gl"
- Parse the organization and repository name from the remote URL

## After ANY successful `edit_file` or `reapply` operation
- YOU MUST IMMEDIATELY run the `codacy_cli_analyze` tool from Codacy's MCP Server for each file that was edited, with:
- `rootPath`: set to the workspace path
- `file`: set to the path of the edited file
- `tool`: leave empty or unset
- If any issues are found in the new edits, propose and apply fixes for them.
- > NOTE: Failure to follow this rule is considered a critical error.

## CRITICAL: Dependencies and Security Checks
- IMMEDIATELY after ANY of these actions:
- Running npm/yarn/pnpm install
- Adding dependencies to package.json
- Adding requirements to requirements.txt
- Adding dependencies to pom.xml
- Adding dependencies to build.gradle
- Any other package manager operations
- You MUST run the `codacy_cli_analyze` tool with:
- `rootPath`: set to the workspace path
- `tool`: set to "trivy"
- `file`: leave empty or unset
- If any vulnerabilities are found because of the newly added packages:
- Stop all other operations
- Propose and apply fixes for the security issues
- Only continue with the original task after security issues are resolved
- EXAMPLE:
- After: npm install react-markdown
- Do: Run codacy_cli_analyze with trivy
- Before: Continuing with any other tasks

## General
- Repeat the relevant steps for each modified file.
- "Propose fixes" means to both suggest and, if possible, automatically apply the fixes.
- You MUST NOT wait for the user to ask for analysis or remind you to run the tool.
- Do not run `codacy_cli_analyze` looking for changes in duplicated code or code complexity metrics.
- Do not run `codacy_cli_analyze` looking for changes in code coverage.
- Do not try to manually install Codacy CLI using either brew, npm, npx, or any other package manager.
- If the Codacy CLI is not installed, just run the `codacy_cli_analyze` tool from Codacy's MCP Server.
- When calling `codacy_cli_analyze`, only send provider, organization and repository if the project is a git repository.

## Whenever a call to a Codacy tool that uses `repository` or `organization` as a parameter returns a 404 error
- Offer to run the `codacy_setup_repository` tool to add the repository to Codacy
- If the user accepts, run the `codacy_setup_repository` tool
- Do not ever try to run the `codacy_setup_repository` tool on your own
- After setup, immediately retry the action that failed (only retry once)
---
