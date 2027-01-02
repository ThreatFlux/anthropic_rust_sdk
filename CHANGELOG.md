# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.9.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.8.0...v0.9.0) (2027-01-02)


### ⚠ BREAKING CHANGES

* the check_my_usage binary is removed from the crate, the release archives and the helper image. Its numbers were made up; AdminApi usage reports and the Anthropic Console have the real ones. The image now runs test_api by default: with ANTHROPIC_API_KEY set it sends one short message that the account is charged for, and it exits 1 without a key or when the request fails. The library API is unchanged.

### Bug Fixes

* remove check_my_usage, which printed made-up usage numbers ([#131](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/131)) ([352169f](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/352169fb38d20aef2d8702e1fa2574ec4013edff))

## [0.8.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.7.0...v0.8.0) (2027-01-02)


### ⚠ BREAKING CHANGES

* the default API version is 2026-10-21 instead of 2023-06-01. To stay on 2023-06-01, use Config::with_api_version(ApiVersion::V2023_06_01), or set OAuthConfig::api_version for OAuthAdminClient. The new version has no temperature, top_p or top_k: requests that set one return InvalidInput. MessageRequest has a new public field, preset_sampling. docs/migration-0.8.md lists every change.

### Features

* use API version 2026-10-21 by default ([#129](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/129)) ([68e44e1](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/68e44e188e24b85fdd7eb02bd53ef64fb402132d))

## 0.8.0 in detail

To stay on API version `2023-06-01`, set it on the configuration:

```rust
let config = Config::new(api_key)?.with_api_version(ApiVersion::V2023_06_01);
```

For `OAuthAdminClient`, set `OAuthConfig::api_version` to the same value. Requests and
responses are then those of 0.7. Code that writes a `MessageRequest` struct literal, or
reads the sampling values of a built preset, still needs the change described below.

The new default was tested against mock servers and the examples of the published
API reference, not against the live service.

### Changed

- **Breaking:** the default API version is `2026-10-21`, the latest stable one, for
  `Client` and `OAuthAdminClient`. It was `2023-06-01`. `ApiVersion::default()` and both
  `API_VERSION` constants changed with it.
- **Breaking:** by default, a request with an explicit `temperature`, `top_p` or `top_k`
  returns `InvalidInput`, as does one with a document block directly in an assistant
  message or with citations on user text. The API has none of these in the new version.
- **Breaking:** by default, `ApiKey::workspace_id` is `None` for every key. Use
  `ApiKey::workspace()`.
- **Breaking:** `MessageRequest` has a new field, `preset_sampling`, which a struct literal
  must set. It holds the temperature and top-p of a builder preset such as `creative()`.
  `temperature` and `top_p` stay `None` after a preset.
- The client sends the sampling values of a preset only under `2023-06-01`, so presets
  that worked before keep working with the new default.

### Added

- `OAuthConfig::api_version`.

The [migration guide](docs/migration-0.8.md) has the details.

## [0.7.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.6.3...v0.7.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* Managed Agents, User Profiles, Dreams, Tunnels, Skills and Admin types follow the published API, errors are non-exhaustive and carry details, and lists return typed pages. docs/migration-0.7.md lists every breaking change with the code to write instead.

### Features

* close the gaps with the current Claude API ([#122](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/122)) ([0556d29](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/0556d2957498f7972827025816338e2e825c5edb))

## 0.7.0 in detail

The new shapes were tested against the examples of the published API reference,
not against the live service.

### Changed

- **Breaking:** Managed Agents, User Profiles, Dreams and Tunnels types follow the
  published API reference; several old shapes failed to read responses or lost
  data. See the [migration guide](docs/migration-0.7.md) for this and every other
  breaking change.
- **Breaking:** `AnthropicError` and its `Api` variant are non-exhaustive, and `Api`
  has `details` with the request ID, error code and retry advice. The type and
  message come from the documented error body.
- **Breaking:** token-paged lists return `TokenPage<T>`. ID-paged lists send
  `after_id` and `before_id`, and token-paged ones `page`.
- **Breaking:** message, stream event, batch, model, file, skill and Admin API types
  have new fields, and several enums have new variants. The role enums of the Admin
  API, `InviteStatus`, `MessageBatchStatus`, `FileStatus` and `DreamStatus` keep
  values that they do not know.
- Objects told apart by `type` keep an unfamiliar kind in `Unknown`. One of a known
  kind with wrong fields is an error that names the problem.
- The default timeout is 10 minutes, up from 60 seconds. On a stream it is the
  longest wait between reads, so a long stream is no longer cut off.
- Retries follow `x-should-retry`, `retry-after-ms` and `retry-after`, and cover HTTP 408, 409 and
  every 5xx status, 529 included.
- `output_format` is sent as `output_config.format`, in batches too.
- Builder presets send sampling values only to models known to accept them.
- When a tool run ends early, `ToolRunnerResult::messages` answers the calls that
  never started with an error result, so that the history can be sent again. A turn
  that paused with a resumption token is the exception: it stays last and its calls
  stay unanswered, since the token needs that. Final results of background calls
  that were still open are then in `ToolRunnerResult::unsent_results`. The
  [migration guide](docs/migration-0.7.md) says when to send them.
- `wait_until_idle` and `wait_for_completion` end at `max_wait` even during a
  request or a pause. With zero they fail without a request.
- User Profiles sends a beta header only for policy attestations, eligibility lists
  and Google data controls. Memory stores send only their own.
- Model checks such as `context_window` and `supports_effort` accept a dated snapshot
  ID.
- `is_retryable` is also true for a request that could not be sent, which the client
  retries too.

### Added

- Clients for analytics, Claude Academy, Claude Code settings, Claude in Slack,
  compliance settings, connectors, external keys and storage, Google data controls,
  the IP allowlist, plugins, project tags, rate limits, RBAC, spend limits, telemetry
  destinations and webhook endpoints, all under `client.admin()?`.
- `Client::compliance_review` for flagged cases, notices and items.
- `Client::rate_limits` with the limits that the latest response reported.
- `Config::with_api_version` and `ApiVersion` for API version `2026-10-21`.
- Toolsets (MCP connector, computer and browser use), newer server tools, message
  threads, resumption, compaction on request, billing policy, `with_extra`, and
  other Messages parameters.
- Background tools in the tool runner, through `ToolRegistry::run_in_background`.
- `OPUS_5_6` and `SONNET_5_6`, `models::retirement_date`, model lifecycle fields and
  `ModelsApi::list_by_lifecycle`.
- `download_version` for Skills, `RequestOptions::with_workspace`, the work queue of
  self-hosted environments, and page walkers for the token-paged lists.
- The examples `managed_agent_session` and `analytics_cost_report`.

### Deprecated

- `OPUS_4_5`, which retires on 2027-01-22, and the retired `SONNET_4_5` and
  `OPUS_4_1`. The two retired models are no longer in the local catalog.
- `WorkspaceApi::delete` and `restore`, and fields that the Admin API does not have.
- `thinking_with_tools`, `RequestOptions::with_1m_context` and `with_user_profiles`,
  and beta header names that have no effect any more.

### Fixed

- A redirect to another host, port or scheme is not followed. That server would have
  received the API key.
- A streamed tool call without arguments no longer fails to collect.
- `create` for messages and completions leaves out `stream`, which made the response
  unreadable. `output_json_schema` keeps the effort that was set before.
- A user agent that is no valid header is an error, not a panic, and a timeout below
  one second is accepted.
- Session event streams report why an event could not be read, and what an API error
  event says.
- `RateLimiter` counts only requests that had to wait as rate limited, and takes a
  window of any length.
- Canceling a batch, and reading an errored batch row, no longer fail.
- An API error event ends a collected stream with the message of the API.
- `Debug` output of `Config` leaves the API keys out.
- `WebhookEvent::parse` reads events about user profiles, external keys and
  external storage, which have no `workspace_id`. The field is an `Option` now.
- Page walkers continue past an empty page that has a next page.
- The local check for assistant prefill lets a paused turn through.
- IDs are percent-encoded in batch, file, model and skill paths.

## [0.6.3](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.6.2...v0.6.3) (2026-12-29)


### Bug Fixes

* **deps:** update crates to the latest stable versions ([a94cc25](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/a94cc25d8b63b3f26551b1b6fd8a13341e4e30f9))
* **deps:** update to Rust 1.101.0 and the latest stable crates ([4a2eb27](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/4a2eb27b812d095be26d9c1f5f5d4e9c9428c186))

## [0.6.2](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.6.1...v0.6.2) (2026-12-26)


### Bug Fixes

* **deps:** update crates to the latest stable versions ([2c9cc02](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/2c9cc02479be337c5772e4a141b4be063d5989c1))
* **deps:** update crates to the latest stable versions ([13d598f](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/13d598f94f9c1eb97a5180347ddfc21b4c2ef358))

## [0.6.1](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.6.0...v0.6.1) (2026-12-07)


### Bug Fixes

* **deps:** upgrade to Rust 1.100.1 and current stable crates ([f78cf91](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/f78cf9119ca2ed4e84ad40fb2cf831fb2faf98d9))
* **deps:** upgrade to Rust 1.100.1 and current stable crates ([f2f933f](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/f2f933f0d06a25cbb25853fff39efd3e98f46357))
* **deps:** upgrade to Rust 1.100.1 and current stable crates ([86ad3b2](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/86ad3b25eef4364f0e7550d745c42be4cd13b379))

## [0.6.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.5...v0.6.0) (2026-11-18)


### ⚠ BREAKING CHANGES

* **sdk:** migrate Anthropic timestamps and calendar dates to Jiff ([#102](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/102))

### Bug Fixes

* **sdk:** migrate Anthropic timestamps and calendar dates to Jiff ([#102](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/102)) ([03cf307](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/03cf307a17cd04e4dfb1a6991e011d3734fee44b))

## [Unreleased]

### Changed

- **Breaking:** public timestamp and calendar-date fields and API parameters use
  the SDK's re-exported Jiff `Timestamp` and `Date`. RFC3339, calendar-only and
  explicit UTC query formats are preserved; see the
  [migration guide](docs/migration-0.6.md).
- Rate-limit reset conversion is fallible: unrepresentable reset values are
  ignored without fabricating the current time. Backoff caps and explicit
  numeric Retry-After priority remain unchanged. No chrono advisory exception
  is introduced.

## [0.5.5](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.4...v0.5.5) (2026-11-14)


### Bug Fixes

* **ci:** adopt publisher v0.7.12 and stabilize release checks ([#99](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/99)) ([5426e0a](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/5426e0a0c7fe27ce355260b897ca68d85266b569))

## [0.5.4](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.3...v0.5.4) (2026-11-13)


### Bug Fixes

* **ci:** adopt verified publisher and Rust 1.100.0 ([#96](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/96)) ([60fe008](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/60fe008259dce2b3c690d325a7aaff884095edc7))
* **ci:** propagate container pipeline failures ([#98](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/98)) ([f984330](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/f9843305503415b2ed97b4e0e565cdc36bea2da3))

## [0.5.3](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.2...v0.5.3) (2026-11-12)


### Bug Fixes

* **release:** serialize image aliases and refresh verified stable tooling ([#94](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/94)) ([749ffff](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/749ffff4388ed517ee89c25f0c71e60453e40a5b))

## [0.5.2](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.1...v0.5.2) (2026-11-12)


### Bug Fixes

* **docker:** refresh stable compiler and runtime image digests ([#92](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/92)) ([d7c5504](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/d7c5504b6381ebe55c3b25e1f0eefd5609ef0d80))

## [0.5.1](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.5.0...v0.5.1) (2026-11-12)


### Bug Fixes

* **deps:** refresh stable SDK dependencies and release tooling ([#90](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/90)) ([291c62c](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/291c62c37c5c802323441a81ace1b84025285904))

## [0.5.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.4.3...v0.5.0) (2026-11-12)


### ⚠ BREAKING CHANGES

* DEFAULT_MODEL changes from claude-sonnet-4-6 to claude-haiku-5-5, so requests that rely on the default go to Haiku 5.5. Haiku 5.5 rejects non-default sampling parameters: presets on the default model no longer send temperature/top_p, and build_validated() now rejects explicit sampling values for models that refuse them. Set .model(...) explicitly to keep the previous behaviour.

### Features

* default to Claude Haiku 5.5 and add current model IDs ([#88](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/88)) ([cac5e99](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/cac5e999763c0fd3c59d7826311bd34342b8d588))

## [0.4.3](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.4.2...v0.4.3) (2026-10-31)


### Bug Fixes

* **deps:** require patched Tokio 1.54.1 ([#81](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/81)) ([31a8741](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/31a8741cd2676e7e7ffba904cd6331e71bea0871))

## [0.4.2](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.4.1...v0.4.2) (2026-10-21)


### Bug Fixes

* update stable dependencies and patch native helper runtime ([#76](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/76)) ([babd764](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/babd764cff6a3dc02a2832c044f12c0a95e09e23))

## [0.4.1](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.4.0...v0.4.1) (2026-10-06)


### Bug Fixes

* **test_api:** stop printing the first characters of ANTHROPIC_API_KEY ([#65](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/65)) ([87d58ae](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/87d58aed38c6c24375795cc8d0f5c5e16686b270))


### Continuous Integration

* **release:** publish a signed multi-arch image with provenance attestations ([#68](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/68)) ([8dde555](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/8dde5557d083bc628d069750f191120996ef091d))

## [0.4.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.3.0...v0.4.0) (2026-10-04)


### ⚠ BREAKING CHANGES

* **sdk:** Evolving content, stop and stream enums require updated matches; public response literals gain fields, Files purpose and list/upload APIs change, Model.capabilities uses ModelCapabilities, and nullable streaming/usage deltas use presence-aware types. Follow docs/migration-0.4.md.

### Features

* **sdk:** implement the reviewed SDK gap plan ([#61](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/61)) ([017130b](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/017130b16f94cd48b0ca1772c4b560bb77a15d08))

## [0.3.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.2.0...v0.3.0) (2026-08-02)


### Features

* update Anthropic API surface ([#42](https://github.com/ThreatFlux/anthropic_rust_sdk/issues/42)) ([60c1c10](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/60c1c102eef27bb4984ca531fc65fb5b2268cf97))

## [0.2.0](https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.1.0...v0.2.0) (2026-06-24)


### Features

* complete API parity and move linux workflows to self-hosted ([c40b217](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/c40b2171c9197efefa9fcbe3c0b92cd003c89367))


### Bug Fixes

* align with current Anthropic API for auth + Batch round-trip ([62990a9](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/62990a9868ae2a893f4e3d3a085c3edc0f8d66e3))
* **ci:** route pull request linux jobs to hosted runners ([723eb04](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/723eb0456c18ec03391c661b9297cbb8e34eb62b))
* **ci:** route pull request linux jobs to hosted runners ([134edb4](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/134edb4989a4786984dbef800574cb51e633de55))
* **ci:** satisfy newer stable clippy ([5c5aae4](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/5c5aae45c6cf66d151e9ace0c1666029f2df3637))
* **ci:** skip benchmark publish when no benchmark output ([e14c9fb](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/e14c9fbcd83f20f17d3c67fce1b0012c47daf434))
* **ci:** stabilize pipeline after dependency upgrade ([33b16dd](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/33b16dd4e78d1a01611514867d5df7e1f0eee929))
* **dependabot:** remove invalid org assignee ([328d162](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/328d16260255abe098509df26a980aa222587472))
* **dependabot:** remove invalid org assignee ([59a91d3](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/59a91d3f6336acd83db9b5c652126bd30b44d39a))
* publish anthropic sdk under threatflux crate ([e5e0522](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/e5e052212c7caa0d8b49bc86f0d5ad818c035b5c))
* **security:** harden dependencies and GitHub workflows ([656ca2b](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/656ca2be6affe9a46378501f57f042723997ee3e))
* **skills:** reject symlinks in directory uploads ([7fc8695](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/7fc86959dbc1a4cc500129c2c04f9dc646963d39))
* **skills:** reject symlinks in directory uploads ([e06c15b](https://github.com/ThreatFlux/anthropic_rust_sdk/commit/e06c15b27493f9b44c5d31296b9864c0e1051c39))

## [Unreleased]

### Changed (0.4 compatibility migration)
- Correct tagged tool-choice serialization; add explicit none and parallel controls.
- Preserve future stop reasons, complete unknown content, nested extension fields,
  signed assistant replay, and evolving response/usage metadata.
- Require complete SSE lifecycles; accumulate cumulative counts with presence-aware
  zero/null handling, preserve unknown events, and bound parsing/producer queues.
- Align Files metadata, purpose-free expiring uploads, token pagination and content
  download paths with the current schema.
- Project supported Messages options into token counting; update the exact model
  catalog and retain detailed Models API capability metadata without guessing support.
- Document breaking enum, struct-literal, Files, ModelCapabilities and delta changes
  in `docs/migration-0.4.md`; stage the migration as an explicit 0.4 release.
- Keep Release Please as the automatic release owner; the manual auto-release
  helper creates a PR instead of independently publishing after CI.

### Added (bounded workflows and OAuth)
- Separate current Skills client and DTOs alongside unchanged dated legacy calls.
- Shared finite lazy page traversal and bounded incremental batch JSONL results.
- Optional registered callback tool runner with finite execution budgets,
  ordered concurrency, cancellation and retained partial transcripts.
- Bearer-only OAuth organization resource/workspace clients and a noninteractive
  JWT-bearer federation provider with explicit identities and rotating token files.
- Mock HTTP and adversarial chunk/cursor/callback/authentication regression coverage,
  plus compile-checked migration, current-resource, OAuth and runner examples.

### Changed (toolchain and dependencies)
- Raise the minimum supported Rust version to 1.99.0 and pin the development,
  CI MSRV, and Docker toolchains to the same stable release.
- Update all direct dependencies to their latest non-yanked stable releases as
  of 2026-10-03, including reqwest 0.13.5, Tokio 1.53.2, thiserror 2.0.21,
  base64 0.23.1, UUID 1.27.0, futures/futures-util 0.3.34, and tokio-test 0.4.6.

### Added (API currency upgrade)
- Current model catalog: `FABLE_5`, `MYTHOS_5`, `OPUS_4_8`, `OPUS_4_7`, `OPUS_4_6`,
  `SONNET_4_6`, `HAIKU_4_5` (plus active legacy `OPUS_4_5`, `SONNET_4_5`, `OPUS_4_1`);
  default model is now `claude-sonnet-4-6`.
- Adaptive thinking (`ThinkingConfig::adaptive` / `adaptive_summarized`, `display`) and
  builder helpers `adaptive_thinking()` / `adaptive_thinking_summarized()`.
- `OutputEffort::XHigh` and agentic `TaskBudget` (`OutputConfig::with_task_budget`).
- Prompt caching wiring: `cache_control` on text/tool/system blocks, cacheable
  `SystemPrompt`/`SystemBlock`, top-level `auto_cache()`, and 1-hour TTL.
- Server-side tool constructors: `Tool::web_search/web_fetch/code_execution/bash/
  text_editor/memory`, plus `strict` and per-tool `cache_control`.
- Refusal handling: `MessageResponse::stop_details` / `is_refusal()`, server-side
  `fallbacks` parameter, `fallback` content block, and new beta-header helpers.
- Models API parity: `Model` now deserializes real list/retrieve responses
  (`max_input_tokens`, nested `capabilities` object, optional `updated_at`).

### Changed
- Retired model constants (`OPUS_4`, `SONNET_4`, `SONNET_3_7`, `HAIKU_3_5`,
  `SONNET_3_5`, `OPUS_3`) marked `#[deprecated]`; examples/docs updated to current models.

### Added
- Initial release of the Anthropic Rust SDK
- Full support for Claude 4 models (Opus 4.1, Opus 4, Sonnet 4)
- Complete API coverage including Messages, Models, Batches, Files, and Admin operations
- Async/await support with tokio runtime
- Server-Sent Events (SSE) streaming for real-time responses
- Builder pattern for constructing API requests
- Automatic retry logic with exponential backoff
- Rate limiting with governor crate
- Comprehensive error handling
- Extended thinking support (up to 64K tokens)
- 1M context window support for Sonnet 4
- Hybrid reasoning modes
- File upload and download capabilities
- Organization and workspace management
- API key management
- Usage tracking and analytics

### Security
- Secure API key handling through environment variables
- TLS/SSL support for all API communications
- Input validation and sanitization

## 0.1.0 - 2025-08-29

### Added
- Initial public release
- Core API functionality
- Basic documentation and examples
- CI/CD pipeline with GitHub Actions
- Code coverage with tarpaulin
- Security auditing with cargo-audit
- Automated dependency updates with Dependabot

### Fixed
- Beta headers logic bug in client.rs
- Code duplication across modules (850+ lines eliminated)
- Clippy warnings and linting issues
- Error handling improvements

### Changed
- Improved builder pattern validation
- Enhanced streaming performance
- Optimized rate limiting with RwLock

### Documentation
- Comprehensive README with examples
- API documentation
- Code examples for all major features
- Contributing guidelines

[Unreleased]: https://github.com/ThreatFlux/anthropic_rust_sdk/compare/v0.6.3...HEAD
