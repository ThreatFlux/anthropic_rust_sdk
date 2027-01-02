# API coverage and maturity

This page records the high-level clients and operations visible in this source
tree. It does not certify live-service parity, account eligibility, or support
for every optional request and response field. Anthropic can change endpoints,
schemas, model availability, and beta requirements independently of this crate.
Use the [official API documentation](https://platform.claude.com/docs/en/api/overview) as the
service authority.

## Status definitions

- **Supported** means the repository implements the core resource operations
  shown in the table and exercises them with unit or mock-server tests.
- **Beta** means the same as Supported for an endpoint that the service itself
  calls a beta. The client adds the beta header.
- **Partial** means useful operations or types exist, but the surface has a
  notable transport, operation, or maturity limitation.
- **Preview** means the source targets a beta or research-preview surface whose
  availability and schema can change independently of a stable crate release.
- **Legacy** means the client exists for compatibility with an older API and is
  not the recommended starting point for new integrations.
- **Types only** means models exist without a dedicated high-level endpoint
  client.

## Core resources

| Surface | Status | Implemented in this SDK | Important limits | Source |
| --- | --- | --- | --- | --- |
| Messages | **Supported** | Create messages, consume typed SSE streams, count tokens, and use typed content/tool models. Toolsets, message threads, resumption, compaction on request, billing policy, and API versions `2026-10-21` (the default) and `2023-06-01` | Strict terminal collection, lossless unknown payloads and presence-aware usage; streaming has no automatic reconnect or retry; the caller adds the beta header of a beta parameter | [client](../src/api/messages.rs) · [models](../src/models/message.rs) · [streaming](../src/streaming/message_stream.rs) |
| Models | **Supported** | List/retrieve models, filter by lifecycle, bounded lazy pagination, full capability and lifecycle metadata, conservative capability queries, and existence checks | Local capability helpers and retirement dates are SDK metadata and can lag the service catalog | [client](../src/api/models.rs) · [models](../src/models/model.rs) |
| Message batches | **Supported** | Create/retrieve/list/cancel/delete, bounded incremental JSONL results, buffered raw/text results, and completion polling | Polling is client-side and the caller chooses both interval and total timeout | [client](../src/api/message_batches.rs) · [models](../src/models/batch.rs) |
| Files | **Supported** | Upload bytes/paths with expiration, token-paged lists and ID lookup, metadata with scope, content download, and deletion | Uploads and downloads are held in memory and sent once, with no automatic retry. Only a list with `scope_id`, for the files of a session, needs a beta header: `with_managed_agents()` | [client](../src/api/files.rs) · [models](../src/models/file.rs) |
| Skills and versions | **Supported** | Separate current and legacy schema clients, skill/version lifecycle, version download as a zip archive, bounded pagination, directory uploads | Legacy client keeps the dated beta header; current client rejects conflicting legacy header selection | [client](../src/api/skills.rs) · [models](../src/models/skill.rs) |
| User Profiles | **Supported** | Create, retrieve, update, list, and delete; action links; eligibility lists with download; Google data controls | Needs no beta header. Eligibility lists, policy attestations and Google data controls are betas, and the client adds their headers. `create_enrollment_url` is for Claude Platform on AWS | [client](../src/api/user_profiles.rs) · [models](../src/models/user_profile.rs) |
| Optional tool runner | **Supported** | Explicit callbacks/decoders, background tools, finite budgets, bounded concurrency, cancellation, complete-turn streaming adapter and partial transcripts | Callback side effects are caller-controlled; unknown replay and compaction need explicit policies; background tools need a model with async tools | [runner](../src/tool_runner.rs) |
| Text completions | **Legacy** | Submit a text-completion request and deserialize the response | Anthropic has retired every model for it; no streaming or broader lifecycle operations; use Messages | [client](../src/api/completions.rs) · [models](../src/models/completion.rs) |

## Administration

Key-based administration goes through `client.admin()?` and requires
`ANTHROPIC_ADMIN_KEY`.

| Surface | Status | Implemented in this SDK | Important limits | Source |
| --- | --- | --- | --- | --- |
| Organization | **Supported** | Retrieve the organization; list, retrieve, update, sign out, and delete users; manage invites; list filters for roles, statuses and email | Admin credentials and organization permissions are enforced by the service; signing out is a beta; the older member calls are deprecated | [client](../src/api/admin/organization.rs) |
| Workspaces | **Supported** | List, retrieve, create, update, and archive workspaces; data residency, tags, external keys, and human review settings; manage workspace members | An archive cannot be undone. `delete` and `restore` are deprecated, because the API reference has neither | [client](../src/api/admin/workspace.rs) |
| API keys | **Supported** | List, retrieve, update, paginate all, and filter keys; scope, principal and key type | The Admin API cannot create, rotate or delete a key. Those helpers return `InvalidInput` | [client](../src/api/admin/api_keys.rs) |
| Usage | **Partial** | Message usage/cost reports and Claude Code usage reports | The older scoped queries, summaries, history, and top-key helpers are deprecated. Compare billing-sensitive results with the Anthropic Console | [client](../src/api/admin/usage.rs) |

### Organization and analytics

These clients come from `client.admin()?` too. Their types are in
`models::organization`. Every list has a `..._pages` or `pages` method that walks
it within finite limits, except where the note says otherwise.

| Surface | Status | Entry point | Operations | Notes |
| --- | --- | --- | --- | --- |
| Analytics | **Supported** | `analytics()` | Activity by user, project, chat project, skill, connector, plugin and artifact; summaries; usage and cost as rows, as time buckets and by user | `usage` and `cost` rows are a beta |
| Claude Academy | **Supported** | `academy()` | List enrollments | |
| Claude Code settings | **Beta** | `claude_code_settings()` | Default settings, settings of RBAC groups, configuration | |
| Claude in Slack | **Beta** | `claude_tag_bundles()`, `claude_tag_slack_channels()`, `claude_tag_slack_workspaces()` | Bundles with their credentials, domains, targets, plugins and repositories; channel and workspace settings | The beta name starts with `experimental` |
| Compliance settings | **Supported** | `compliance_settings()` | Get, update | |
| Connectors | **Beta** | `connectors()`, `connector_requests()`, `connector_request_blocks()` | List and get connectors and their RBAC roles; approve or deny requests; block requests | |
| External keys | **Supported** | `external_keys()` | Create, get, list, update, delete, validate | |
| External Storage | **Beta** | `external_storage()` | Create, get, list, update, delete, activate | |
| Google data controls | **Beta** | `google_data_controls()` | Get, update | An update needs another key: see [below](#calls-that-need-another-key) |
| IP allowlist | **Beta** | `ip_allowlist()` | Get, update | |
| Plugins | **Supported** | `plugins()`, `plugin_marketplaces()` | Plugin lifecycle, versions and downloads, installation settings, shares; marketplace settings and validation | Uploads and downloads are sent once |
| Project tags | **Beta** | `project_tags()` | Tag keys and values, tags of a project | |
| Rate limits | **Supported** | `rate_limits()`, `workspace_rate_limits(id)` | List; update for a workspace | |
| RBAC | **Supported** | `rbac_groups()`, `rbac_roles()` | Group lifecycle and members; roles and their permissions | Roles are read-only |
| Spend limits | **Supported** | `spend_limits()` | Set, get, list, delete, effective limits; approve or deny increase requests | Listing limits is a beta |
| Telemetry destinations | **Supported** | `telemetry_destinations()` | Create, get, list, update, delete, test, workspaces | |
| Webhook endpoints | **Beta** | `webhook_endpoints()` | Create, get, list, update, delete, new signing secret | Pages by item ID; no page walker |

Sources: [clients](../src/api/organization) · [models](../src/models/organization).

### Compliance review

`client.compliance_review()` is **Supported**. With an Admin API key it lists and
gets flagged cases, responds to a case, and lists notices. Getting an item of a
case with `get_item` needs [another key](#calls-that-need-another-key). The rest of
the separate Compliance API has no client. See the [client](../src/api/compliance.rs)
and [models](../src/models/compliance.rs).

### Calls that need another key

Two calls send the key in `Config::admin_key` (`ANTHROPIC_ADMIN_KEY`), like the
calls beside them, but the API does not take an Admin API key for them. Make a
second `Client` for each, with the right key in that setting:

| Call | Key to set as the admin key | Also needed |
| --- | --- | --- |
| `compliance_review().get_item(...)` | A Compliance Access Key with the `read:compliance_review_items` scope | For a message that was recorded with a user profile, an `anthropic-user-profile-id` header with the profile's ID, set with `RequestOptions::with_header` |
| `admin()?.google_data_controls().update(...)` | An organization-scoped API key of a user or service account; an Admin API key gets a 403 | |

### OAuth administration

The separate `OAuthAdminClient` uses bearer credentials for the following
OAuth-only resources; these endpoints reject Admin API keys.

| Surface | Status | Implemented in this SDK | Important limits | Source |
| --- | --- | --- | --- | --- |
| OAuth service accounts | **Supported** | Create/get/list/update/archive, account and workspace membership operations, bounded token pagination | Admin-role creation/promotion requires an interactive user credential | [client and DTOs](../src/oauth/resources.rs) |
| OAuth federation issuers and rules | **Supported** | Create/get/list/update/archive, rule workspace bindings, typed JWKS configurations | API callers can modify only workspace developer/inference rules; broader-scope bootstrap uses the Console | [client and DTOs](../src/oauth/resources.rs) |
| Federation token provider | **Supported** | Explicit JWT-bearer exchange, rotating token-file reread, expiry-aware shared OAuth client refresh | Requires an existing trusted rule and eligible service account/workspace; no interactive login or implicit metadata discovery | [provider](../src/oauth/wif.rs) · [transport](../src/oauth/mod.rs) |

## Beta and research-preview resources

These clients are intentionally separated from core coverage. Before use,
confirm that the endpoint is available to the target account. Each client adds
the beta header that its endpoints need.

| Surface | Status | Implemented in this SDK | Source |
| --- | --- | --- | --- |
| Dreams | **Preview** | Create, list, retrieve, archive, and cancel, with a page walker and a choice of where the result goes | [client](../src/api/dreams.rs) · [models](../src/models/dream.rs) |
| MCP Tunnels | **Preview** | Tunnel create/retrieve/list/archive, token reveal/rotation, certificate lifecycle, and page walkers | [client](../src/api/tunnels.rs) · [models](../src/models/tunnel.rs) |
| Managed Agents | **Beta** | Agents and versions, environments and their work queue, sessions, events/streams, resources, threads, vaults/credentials, memory stores/memories/versions, and deployments/runs | [clients](../src/api/managed_agents) · [models](../src/models/managed_agents) |
| Webhook events | **Types only** | Forward-compatible event envelope and payload models | [models](../src/models/webhook.rs) |

## Operational behavior that affects coverage

- The generic `Client::request` and `Client::request_admin` methods are public
  escape hatches, but their existence does not make an unmodeled endpoint
  supported.
- Core message/content/usage and current resource DTOs retain unknown payloads
  and metadata. Unsupported delta accumulation fails explicitly while raw events
  remain available. Managed Agents, User Profiles, Dreams, Tunnels and the
  organization types keep unknown kinds and enum values as received, and refuse a
  known kind with wrong fields. Unknown fields are kept wherever there is an
  `extra`: in a struct, in an enum variant that wraps one, or in the variant
  itself, as in every known kind of `SessionEvent`. Variants without one, such as
  `DreamInput::Sessions`, drop them, and so can other older resource types.
- Non-streaming retry behavior applies below each resource client. Read
  [configuration and operations](configuration.md#retries-and-idempotency)
  before relying on it for create or mutation calls.
- A module's presence does not prove that every operation is exercised against
  the live service. The default test suite uses unit and mock-server coverage;
  live tests are opt-in.
- `tests/reference_test.rs` plays the example requests and responses that the API
  reference publishes for Managed Agents, Dreams, Tunnels, Skills, Files, Models,
  User Profiles, compliance review, the organization clients, and the users,
  invites, API keys and workspaces of the Admin API. It checks the method, path, query, beta header and body, and that the types
  read the whole response. The examples were taken on 2026-12-29. None of this
  was tried against the live service.

## Not covered

- Clients for Claude on Amazon Bedrock, Google Cloud and Microsoft Foundry. A
  custom base URL does not add their authentication.
- The Compliance API beyond compliance review.
- Progress updates from background tools in the tool runner.

See the [0.8](migration-0.8.md), [0.7](migration-0.7.md), [0.6](migration-0.6.md) and
[0.4](migration-0.4.md) migration guides for source compatibility.

## Reporting a mismatch

When the live API and this page disagree, please open an issue containing:

1. The official Anthropic reference URL and the date checked.
2. The endpoint, field, event, or behavior that differs.
3. The crate version or Git commit used.
4. A minimal reproduction with credentials and customer data removed.

Never include API keys, admin keys, authorization headers, uploaded customer
files, or unredacted production prompts and responses.
