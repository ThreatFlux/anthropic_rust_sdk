# Migrating to the 0.7 API

This guide covers every breaking change since 0.6.3. Most of them come from
rebuilding types against the published API reference: several old shapes made
reads fail or lose data. The changes need a 0.7 release because public fields,
enum variants, method signatures and a few defaults change.

The new shapes were tested against the example requests and responses in the
published reference, played by a mock server. They were not tried against the
live service. Run your own check against a test workspace before you rely on a
beta or administration endpoint.

Changes that the compiler does not report are marked **Silent**. Read those
first:

- [Requests that are not streamed may take up to 10 minutes](#timeouts-and-retries).
- [Model checks answer differently for retired models](#models).
- [Error messages hold other text](#errors), and
  [more failures are retried](#timeouts-and-retries).
- [Fields that the SDK now models are no longer in `extra`](#patterns-that-repeat).

The code below leaves out imports. The types are exported at the crate root or
in `threatflux_anthropic_sdk::models`.

## Patterns that repeat

**Non-exhaustive types.** Most rebuilt structs and enums are `#[non_exhaustive]`.
Build a request with `new(required, fields)` and the setter of each optional
field. Match an enum with a wildcard arm, and add `..` to patterns that name
fields. In a test, build a response with `serde_json::from_value`.

**Unknown values.** String enums keep a value they do not know in
`Unknown(String)`, and tagged objects keep the JSON in `Unknown(Value)`. A unit
`Unknown` variant that existed before now holds the value. An object gets there
only with an unfamiliar `type`: one whose `type` the SDK knows still fails to read
when its other fields are wrong. `AgentEffort`, `SessionAgentRef`,
`MultiagentRosterEntry` and `MultiagentPredefinedAgent` also read from a bare
string, such as `"high"` or an agent ID, because the API takes one in requests.
`Unknown` keeps that string and sends it unchanged.

**Fields that an update can clear.** In update requests these fields are
`FieldUpdate<T>`. The setter sends a value. Assign `FieldUpdate::Null` to clear
the field, and leave it alone to keep the stored value.

**Fields the SDK does not model.** Rebuilt requests have `with_extra(name, value)`.
Rebuilt response structs keep unknown fields in `extra`, and the constant `type`
field is there too, except in Dreams and Tunnels types, which keep `object_type`. An enum variant keeps unknown fields when it wraps such a
struct, like `SessionResourceParams::MemoryStore`, or has its own `extra`, like
every known kind of `SessionEvent`. Other variants drop them, such as
`DreamInput::Sessions`. The `object_type` field is gone from Managed Agents and
User Profiles types.

**Silent:** a field that the SDK now models is no longer in `extra`. Code that read
it there still compiles and finds nothing, so read the field instead. Examples are
the `name` and `input` of `SessionEvent::AgentCustomToolUse`, the `archived_at` of
a `Session` or `Agent`, `Memory::path`, `File::scope` and `Workspace::tags`.

**Maps and lists.** Setters replace a whole map or list. `metadata(key, value)`
and helpers such as `add_tool` are gone from the rebuilt requests. In the requests
themselves, lists and maps such as `tools`, `resources` and `metadata` are an
`Option`. In update requests of Managed Agents, the values of `metadata` are
`Option<String>`: write `Some(value)`, or `None` to remove a key.

**Times and optional fields.** Fields that held an RFC 3339 `String` are now
`Timestamp`. Fields that the API always sends are no longer optional, times
included. For example, `Session::environment_id` is a `String`. The other way
round, `Credential::display_name` is an `Option`, which `name` was not.

## Errors

`AnthropicError` and its `Api` variant are non-exhaustive, and `Api` has a
`details` field. Build one with `AnthropicError::api_error` or
`AnthropicError::from_response_parts`.

Before:

```rust
match client.models().list(None, None).await {
    Err(AnthropicError::Api { status, message, error_type }) => {
        eprintln!("{status} {error_type:?}: {message}");
    }
    Err(error) => return Err(error),
    Ok(models) => println!("{} models", models.data.len()),
}
```

Now:

```rust
match client.models().list(None, None).await {
    Err(AnthropicError::Api { status, message, error_type, details, .. }) => {
        eprintln!("{status} {error_type:?}: {message} ({:?})", details.request_id);
    }
    Err(error) => return Err(error),
    Ok(models) => println!("{} models", models.data.len()),
}
```

**Silent:** `message` and `error_type` are now read from the nested error object
that the API documents. Before, `message` held the whole JSON body and
`error_type` was `None` for that shape. Code that parsed the message should read
`error_type`, `error_code()`, `request_id()` and `retry_after()` instead. A body
in another form, such as an HTML page from a proxy, is still the message, cut
off after 64 KiB or 10 seconds.

### Timeouts and retries

All of these are **silent**:

- The default timeout is 600 seconds, up from 60. This covers
  `Config::new`, `Config::from_env` and an unset `ANTHROPIC_TIMEOUT`. Set
  `with_timeout(Duration::from_secs(60))` to keep the old limit.
- On a streamed response the configured timeout is now the longest wait for the
  response head and between reads. It no longer ends a stream that is still
  sending. `RequestOptions::with_timeout` remains a deadline for the whole
  response.
- HTTP 408, 409 and every 5xx status are retried, 529 included. Before, the list
  was 429, 500, 502, 503 and 504. `is_retryable()` follows the same rule.
- A response header can overrule the status: `x-should-retry` decides whether to
  retry. `retry-after-ms`, or else `retry-after` in seconds or as a date, sets the
  wait, unless it is zero.
- Without them, waits start at up to half a second and stay at or below
  8 seconds. They started at about one second and went up to 60.
- When the waits of one request would pass five minutes in total, the error is
  returned at once.
- A redirect to another host, port or scheme is not followed, because that server
  would get the API key. It is an API error with the status of the redirect.

`RequestOptions::with_header` now replaces an earlier header whatever the case of
its name. A request fails with `InvalidInput` if the public `headers` map holds
two values for one header under names that differ only in case. Before, either
value could be sent. Spaces and tabs around a custom header value are no longer
sent.

`Config` has a new `api_version` field. A struct literal must set it;
`Config::new` and the setters are unchanged. `Debug` no longer prints the keys.

## Messages

`StreamEvent::ContentBlockDelta` has a `replayed` field and
`StreamEvent::ContentBlockStop` an `incomplete` field.

Before:

```rust
match event {
    StreamEvent::ContentBlockDelta { index, delta } => println!("{index}: {delta:?}"),
    StreamEvent::ContentBlockStop { index } => println!("{index} done"),
    _ => {}
}
```

Now:

```rust
match event {
    StreamEvent::ContentBlockDelta { index, delta, .. } => println!("{index}: {delta:?}"),
    StreamEvent::ContentBlockStop { index, .. } => println!("{index} done"),
    _ => {}
}
```

These structs have new fields, so a struct literal no longer compiles without
them: `Message`, `MessageRequest`, `OutputConfig`, `TaskBudget`, `StopDetails`
and `TokenCountRequest`. Use the constructors and setters:

Before:

```rust
let message = Message {
    role: Role::User,
    content: vec![ContentBlock::text("Hello")],
    metadata: None,
};
```

Now:

```rust
let message = Message::new(Role::User, vec![ContentBlock::text("Hello")]);
```

`StopReason` gains `ServerTimeout`, `Compaction` and `SchemaEnforcementFailed`.
These values used to arrive as `StopReason::Unknown`. `ToolRunnerTermination`
gains the same three. Both enums were non-exhaustive already.

When a tool run ends early, `ToolRunnerResult::messages` now ends with an error
result for each call that never started. Before, those calls had no result, and
the API refuses such a history. Remove code that adds these results itself. Calls
in `started_calls` can still lack a result, because only you know what they did.

A reply that paused with a resumption token has to come last when you send the
token back. So nothing follows it in `messages`, and its calls have no result. If
background calls from earlier turns were still open, their final results are in
the new `unsent_results`. Put them into the next user message that you write.

**Silent** changes to what a request sends:

- `output_format` is sent as `output_config.format`, in batches too. A request
  that sets both to different values fails with `InvalidInput`.
- `thinking_with_tools` and `ThinkingConfig::enabled_with_tools` are deprecated
  and no longer send `allow_tool_use`. Use `thinking`.
- `with_extended_thinking_tools()` sends `interleaved-thinking-2025-05-14`. The
  name it sent before is not documented.
- The builder presets send sampling values only to models that are known to
  accept them, retired ones included. A model ID that the SDK does not know no
  longer gets the preset `temperature` and `top_p`. Set them explicitly if it
  needs them.
- `output_json_schema` keeps the effort and other output settings that were set
  before. It used to drop them.
- `messages().create` and `completions().create` leave out `stream`. With it, the
  response could not be read.
- `TokenCountRequest::from_message` also refuses a request that uses `thread`,
  `resumption`, `compaction` or extra parameters, because the count would not
  match.

### Models

`SONNET_4_5` and `OPUS_4_1` are deprecated constants, because Anthropic has
retired both models. `OPUS_4_5` is deprecated ahead of its retirement on
2027-01-22 and stays in the catalog.

**Silent:** for the two retired models `is_valid_model` and the `supports_*`
checks (except `supports_sampling_parameters`) return `false`, and
`context_window` and `max_output_tokens` return `None`. `retirement_date` gives
the date. `support` returns `Support::Unknown` for them. The checks also accept
a dated snapshot ID and look up its undated name, and `build_validated()` applies
the limits of the model to it.

`DEFAULT_COMPLETION_MODEL`, `RequestOptions::with_1m_context`,
`RequestOptions::with_user_profiles` and the constants `PROMPT_TOOLS`,
`CONTEXT_1M`, `EXTENDED_THINKING_TOOLS` and `USER_PROFILES` in `beta_headers`
are deprecated. A build that denies warnings has to drop them.

## Batches and paging

`MessageBatchStatus` is non-exhaustive and has `Canceling` and
`Unknown(String)`. Without them, `cancel()` failed on the response to its own
request.

Before:

```rust
let batch = client.message_batches().retrieve("msgbatch_1", None).await?;
match batch.processing_status {
    MessageBatchStatus::InProgress | MessageBatchStatus::Pending => println!("running"),
    MessageBatchStatus::Completed => println!("done"),
    MessageBatchStatus::Failed | MessageBatchStatus::Cancelled => println!("stopped"),
}
```

Now:

```rust
let batch = client.message_batches().retrieve("msgbatch_1", None).await?;
match batch.processing_status {
    MessageBatchStatus::InProgress => println!("running"),
    MessageBatchStatus::Canceling => println!("finishing after a cancel"),
    MessageBatchStatus::Completed if batch.is_cancelled() => println!("canceled"),
    MessageBatchStatus::Completed => println!("done"),
    other => println!("{other}"),
}
```

- `is_cancelled()` is true for a batch that ended after a cancel request. The
  API reports such a batch as ended, so the old check never matched.
- `MessageBatch` has `cancel_initiated_at` and `archived_at`, and
  `BatchResultError` has `details` and `request_id`. Struct literals must set
  them. `BatchResultError` is written in the nested form that the API uses, and
  read in both forms.
- `Completed` is written as `"ended"`, the value the API uses, not `"completed"`.
- `request_counts.total` is the sum of the other counts when the API sends no
  total. `completion_percentage()` counts expired requests too.

Managed Agents, Dreams, Tunnels and User Profiles page with a token. Their list
types are now `TokenPage<T>` instead of `PaginatedResponse<T>`: `next_page`
replaces `first_id` and `last_id`, and `has_more` is a method. The old cursor
parameters had names that these endpoints do not read.

Before:

```rust
let first = client.agents().list(Some(Pagination::new().with_limit(50)), None).await?;
if first.has_more {
    let cursor = first.last_id.unwrap_or_default();
    let next = Pagination::new().with_limit(50).with_after(cursor);
    client.agents().list(Some(next), None).await?;
}
```

Now:

```rust
let first = client.agents().list(Some(Pagination::new().with_limit(50).try_into()?), None).await?;
if let Some(token) = first.next_page {
    let next = AgentListParams::new().limit(50_u32).page(token);
    client.agents().list(Some(next), None).await?;
}
```

Or let the SDK walk the pages:

```rust
let limits = PaginationLimits::new(10, 1_000)?;
let agents = client.agents().pages(AgentListParams::new(), limits, None)?;
println!("{} agents", agents.collect_items().await?.len());
```

- `list(None, None)` still compiles. For Managed Agents and User Profiles, a
  `Pagination` converts with `.try_into()?` into the parameter type of the list.
  `DreamListParams` and `TunnelListParams` still hold a `Pagination`.
- `Pagination::after` holds the page token. There is no reverse cursor: Dreams,
  Tunnels and the conversion return an error for `before`.
- **Silent:** Models and Message Batches send `after_id` and `before_id`, the
  names those endpoints read. Before, a cursor was ignored.

## Managed Agents

The types and clients were rebuilt from the published reference. The entry
points on `Client` keep their names. All types are in
`threatflux_anthropic_sdk::models::managed_agents`. Import them from there: some
moved between its submodules.

### Agents

Before:

```rust
let request = AgentCreateRequest::new(
    "Support",
    AgentModel::configured("claude-opus-5-5", None, "high"),
)
.metadata("team", "support")
.add_mcp_server(McpServer::url("github", "https://mcp.example.com"))
.add_skill(AgentSkillRef::latest("skill_1"))
.add_tool(AgentTool::Custom {
    name: "get_order".into(),
    description: "Look up an order".into(),
    input_schema: json!({"type": "object"}),
});
let agent = client.agents().create(request, None).await?;
let version: String = agent.version;
client.agents().get_version(&agent.id, &version, None).await?;
```

Now:

```rust
let request = AgentCreateRequest::new(
    "Support",
    AgentModel::new("claude-opus-5-5").effort(AgentEffort::High),
)
.metadata(HashMap::from([("team".into(), "support".into())]))
.mcp_servers(vec![McpServer::new("github", "https://mcp.example.com")])
.skills(vec![AgentSkill::Custom { skill_id: "skill_1".into(), version: None }])
.tools(vec![AgentTool::Custom(CustomTool::new(
    "get_order",
    "Look up an order",
    CustomToolInputSchema::new(),
))]);
let agent = client.agents().create(request, None).await?;
let version: i64 = agent.version;
client.agents().get_version(&agent.id, version, None).await?;
```

- `AgentModel` is a struct, so read `agent.model.id` without parentheses.
- `AgentSkillRef` is the enum `AgentSkill`, which says whether Anthropic or your
  organization made the skill.
- `CustomTool::new` takes the name, the description and the input schema.
- `AgentTool::AgentToolset` has `default_config` and `configs` in place of
  `extra`. `AgentTool::McpToolset` has them too, and `mcp_server_name`, in place
  of `name` and `allowed_tools`.
- `Multiagent` is an enum and `MultiagentMember` is
  `MultiagentCoordinatorAgent`. Requests use `MultiagentParams` with
  `MultiagentRosterEntry`.
- Versions are `i64` everywhere, in `AgentUpdateRequest::version` too.
- `versions(agent_id)` is new and lists the versions of an agent.

### Sessions

`SessionCreateRequest::new` takes the environment ID, which the API requires.

Before:

```rust
let request = SessionCreateRequest::new("agent_1")
    .environment("env_1")
    .add_vault("vlt_1")
    .add_resource(SessionResourceSpec::MemoryStore {
        memory_store_id: "memstore_1".into(),
        access: Some("read_only".into()),
        instructions: None,
    })
    .initial_event(json!({
        "type": "user.message",
        "content": [{"type": "text", "text": "Hello"}]
    }));
let session = client.sessions().create(request, None).await?;
```

Now:

```rust
let request = SessionCreateRequest::new("agent_1", "env_1")
    .vault_ids(vec!["vlt_1".into()])
    .resources(vec![SessionResourceParams::MemoryStore(
        MemoryStoreResource::new("memstore_1").access(MemoryStoreAccess::ReadOnly),
    )])
    .initial_events(vec![SendEvent::user_text("Hello")]);
let session = client.sessions().create(request, None).await?;
```

- `SessionAgentRef` converts from `&str` and `String`, and both mean the latest
  version of the agent. Replace `SessionAgentRef::versioned(id, "3")` with
  `SessionAgentRef::Agent { id, version: Some(3) }`. `SessionAgentRef::id()` is
  gone, so match on the kind.
- `SessionResourceSpec` is `SessionResourceParams` in requests and
  `SessionResource` in responses. Both are enums, so match on the kind to read
  an ID.
- `Session::agent` holds the agent's settings, not a reference, and
  `Session::stop_reason` is gone. Read the reason from the session's
  `SessionStatusIdle` event.
- `resources(id).add(...)` is `add_file(file_id, mount_path, options)`.
  Pass repositories and memory stores when you create the session.
  `SessionResourceUpdateRequest::new` takes the new authorization token, the one
  thing it can change.
- `SessionThread::status` is a `SessionThreadStatus`. `title` is gone and
  `agent_id` is `agent`, which holds the thread's agent.
- `sessions().list()` and `pages()` are new.
- `wait_until_idle` keeps to `max_wait` in the middle of a request or a pause
  too. With zero it fails without a request. Use `get` for one check. The same
  goes for the batches' `wait_for_completion` and `retrieve`.

### Session events

`SessionEventMeta` is gone, and stored events have `id` and `processed_at` as
fields. In events that you send, `processed_at` is an `Option`. The previews
`EventStart` and `EventDelta` have neither field. `SessionEvent::id()` returns
`None` for those and for unknown events.

Before:

```rust
let events = client.sessions().events("sesn_1");
let mut stream = events.stream(None).await?;
while let Some(event) = stream.next().await {
    match event? {
        SessionEvent::AgentMessage { meta, content } => println!("{}: {content:?}", meta.id),
        SessionEvent::StatusIdle { stop_reason: Some(SessionStopReason::EndTurn), .. } => break,
        SessionEvent::Unknown => println!("unknown event"),
        _ => {}
    }
}
```

Now:

```rust
let events = client.sessions().events("sesn_1");
let mut stream = events.stream(None).await?;
while let Some(event) = stream.next().await {
    match event? {
        SessionEvent::AgentMessage { id, content, .. } => println!("{id}: {content:?}"),
        SessionEvent::SessionStatusIdle { stop_reason: SessionStopReason::EndTurn, .. } => break,
        SessionEvent::Unknown(json) => println!("unknown event: {json}"),
        _ => {}
    }
}
```

| Before | Now |
| --- | --- |
| `StatusIdle`, `StatusRunning`, `StatusRescheduled`, `StatusTerminated` | `SessionStatusIdle`, `SessionStatusRunning`, `SessionStatusRescheduled`, `SessionStatusTerminated` |
| `SpanOutcomeEvalStart`, `SpanOutcomeEvalEnd` | `SpanOutcomeEvaluationStart`, `SpanOutcomeEvaluationEnd` |
| `ThreadStarted`, `ThreadCompleted` | `SessionThreadCreated`, and the `SessionThreadStatus...` variants |
| `Unknown` | `Unknown(Value)`, which holds the event as received |

| `SessionStopReason` before | Now |
| --- | --- |
| `EndTurn` | `EndTurn` |
| `ToolConfirmation`, `AwaitingInput` | `RequiresAction { event_ids }`, with the IDs of the events that wait for you |
| `OutcomeDefined`, `Other` | No counterpart. New: `RetriesExhausted`, `BudgetReached`, `Refusal`, `Unknown(Value)` |

`AgentThinking` has no text. `AgentToolUse` has no `tool_use_id`; its `id` is the
one to answer with. Other fields that changed, in `SessionEvent` and `SendEvent`:

| Before | Now |
| --- | --- |
| `UserToolConfirmation { approve }` | `result`, a `ToolConfirmation` |
| `UserCustomToolResult { tool_use_id, content }` | `custom_tool_use_id`, and `content` is an `Option` of a list of blocks |
| `SystemMessage { content }` | A list of blocks |
| `AgentToolUse { input }` | A map |
| `AgentToolResult { content }` | An `Option` of a list of blocks |
| `SessionError { error }` | A struct, `SessionError` |
| `thread_id` | `session_thread_id` |

`SessionStopReason` no longer implements `Eq`.

Sending returns `SendSessionEvents`, whose `data` lists the events, and the
helpers take typed content.

Before:

```rust
let events = client.sessions().events("sesn_1");
let sent = events.send_user_message("Hello", None).await?;
events.custom_tool_result("sevt_1", json!("42"), None).await?;
events.define_outcome(json!({"description": "Answer the question"}), None).await?;
events.stream_with_event_deltas(&["agent.message".to_string()], None).await?;
```

Now:

```rust
let events = client.sessions().events("sesn_1");
let sent = events.send_user_message("Hello", None).await?.data.unwrap_or_default();
events.custom_tool_result("sevt_1", vec![ContentBlock::text("42")], None).await?;
let rubric = OutcomeRubric::Text { content: "The answer cites a source".into() };
events.define_outcome("Answer the question", rubric, None).await?;
events.stream_with_event_deltas(&[EventDeltaType::AgentMessage], None).await?;
```

`SendEvent` variants changed in the same way. Prefer its constructors:
`user_text`, `interrupt`, `confirm_tool`, `custom_tool_result`, `define_outcome`
and `system`.

### Environments, vaults and credentials

Before:

```rust
let config = EnvironmentConfig::Cloud { networking: NetworkingConfig::Unrestricted {} };
client.environments().create(EnvironmentCreateRequest::new("Build", config), None).await?;

let vault = client.vaults().create(VaultCreateRequest::new("Production"), None).await?;
println!("{}", vault.name);
let kind = CredentialKind::StaticBearer { token: Some("secret".into()) };
let request = CredentialCreateRequest::new("GitHub", kind);
client.vaults().credentials(&vault.id).create(request, None).await?;
```

Now:

```rust
let config = EnvironmentConfig::Cloud {
    networking: Some(NetworkingConfig::Unrestricted),
    packages: None,
};
client.environments().create(EnvironmentCreateRequest::new("Build").config(config), None).await?;

let vault = client.vaults().create(VaultCreateRequest::new("Production"), None).await?;
println!("{}", vault.display_name);
let auth = CredentialAuthParams::StaticBearer {
    mcp_server_url: "https://mcp.example.com".into(),
    token: "secret".into(),
};
let request = CredentialCreateRequest::new(auth).display_name("GitHub");
client.vaults().credentials(&vault.id).create(request, None).await?;
```

- `Vault::name` and `Credential::name` are `display_name`.
- `CredentialKind` is `CredentialAuthParams` in requests, `CredentialAuth` in
  responses and `CredentialAuthUpdate` in updates. Secrets are `SecretString`,
  which `Debug` does not print.
- The fields of `NetworkingConfig::Limited` are optional, and
  `EnvironmentConfig::SelfHosted` is a unit variant.
- `environments().work(environment_id)` is new. A self-hosted worker polls,
  acknowledges and stops work with it.

`delete` on sessions, environments, vaults, credentials, session resources,
memories and memory stores returns a typed confirmation instead of `()`.

### Memory stores

A memory has a path. The version methods moved from the memories of a store to
`memory_stores().versions(store_id)`.

Before:

```rust
let memories = client.memory_stores().memories("memstore_1");
let memory = memories.create(MemoryCreateRequest::new("Prefers email"), None).await?;
memories.get(&memory.id, None).await?;
memories.list_versions(&memory.id, None, None).await?;
memories.redact(&memory.id, MemoryRedactRequest::new(), None).await?;
memories.delete(&memory.id, None).await?;
```

Now:

```rust
let memories = client.memory_stores().memories("memstore_1");
let request = MemoryCreateRequest::new("/contact.md", "Prefers email");
let memory = memories.create(request, None, None).await?;
memories.get(&memory.id, None, None).await?;
let versions = client.memory_stores().versions("memstore_1");
versions.list(Some(MemoryVersionListParams::new().memory_id(&memory.id)), None).await?;
versions.redact(&memory.memory_version_id, None).await?;
memories.delete(&memory.id, None, None).await?;
```

- `create`, `get`, `update` and `delete` take their query parameters before the
  options.
- `memories.list` returns `MemoryListItem`, which is a memory or a path prefix.
- `redact` takes a version ID and no reason, and returns the version.
- Memories have no `metadata`, and `version` is `memory_version_id`.
- Memory store requests send only the `agent-memory-2026-07-22` header. Do not
  add `with_managed_agents()` to them: the API refuses both together.

### Deployments

Before:

```rust
let schedule = DeploymentSchedule::cron("0 9 * * 1").timezone("Europe/Berlin");
let request = DeploymentCreateRequest::new("Weekly report", "agent_1")
    .environment("env_1")
    .schedule(schedule);
let deployment = client.deployments().create(request, None).await?;
client.deployments().runs(&deployment.id).trigger(None).await?;
client.deployments().runs(&deployment.id).list(None, None).await?;
client.deployments().delete(&deployment.id, None).await?;
```

Now:

```rust
let request = DeploymentCreateRequest::new(
    "Weekly report",
    "agent_1",
    "env_1",
    vec![SendEvent::user_text("Write the weekly report")],
)
.schedule(DeploymentSchedule::new("0 9 * * 1", "Europe/Berlin"));
let deployment = client.deployments().create(request, None).await?;
client.deployments().run(&deployment.id, None).await?;
let of_deployment = DeploymentRunListParams::new().deployment_id(&deployment.id);
client.deployments().runs().list(Some(of_deployment), None).await?;
client.deployments().archive(&deployment.id, None).await?;
```

- The API has no endpoint to delete a deployment, so `delete` is gone. `archive`,
  `pause` and `unpause` are new.
- `DeploymentSchedule::cron` the field is `expression`, and the time zone is
  required.
- `Deployment::agent` is an `AgentReference` and `Deployment::resources` holds
  `DeploymentResource`. `DeploymentCreateRequest::new` takes an `AgentReference`
  too. An ID converts to one, and `AgentReference::new(id).version(3)` names a
  version. `DeploymentRun::status` is gone; read `error`.

## Dreams and Tunnels

Before:

```rust
let dream = client.dreams().get("drm_1", None).await?;
let created: String = dream.created_at;
if let DreamStatus::Unknown = dream.status {
    println!("{created}: unknown status");
}
let token = client.tunnels().reveal_token("tnl_1", None).await?;
let secret: String = token.tunnel_token;
```

Now:

```rust
let dream = client.dreams().get("drm_1", None).await?;
let created: Timestamp = dream.created_at;
if let DreamStatus::Unknown(status) = &dream.status {
    println!("{created}: {status}");
}
let token = client.tunnels().reveal_token("tnl_1", None).await?;
let secret: &str = token.tunnel_token.expose_secret();
```

- Times on `Dream`, `Tunnel` and `TunnelCertificate` are `Timestamp`.
- `DreamInput` has an `Unknown(Value)` variant and is non-exhaustive.
- The counters of `DreamUsage` are `u64`.
- `Dream`, `DreamOutput`, `DreamError`, `DreamUsage`, `DreamCreateRequest`,
  `Tunnel`, `TunnelToken` and `TunnelCertificate` are non-exhaustive. Replace a `DreamCreateRequest`
  literal with `DreamCreateRequest::new(inputs, model)` and its setters.
- **Silent:** the `status` filters of a dream list are sent as `statuses[]`, the
  name the endpoint reads.

## Skills, Files and Models

`Model::updated_at` is an `Option`. The API does not send it, and the SDK used to
fill in the current time.

Before:

```rust
let model = client.models().get("claude-opus-5-6", None).await?;
println!("{} updated {}", model.id, model.updated_at);
```

Now:

```rust
let model = client.models().get("claude-opus-5-6", None).await?;
println!("{} created {}, {:?}", model.id, model.created_at, model.lifecycle);
```

- `Model` also has `lifecycle`, `deprecated_at`, `retires_at`, `line` and
  `allowed_fallback_models`. `is_deprecated()` reads `lifecycle` first and is
  true for a retired model.
- `File` has a `scope`.
- `FileStatus` is non-exhaustive and has `Unknown(String)`.
- `SkillDeleteResponse` has `skill_id` and `SkillVersionDeleteResponse` has
  `skill_version_id`.

Struct literals of these types must set the new fields.

## Admin API

`UserRole`, `UserUpdateRole`, `InviteCreateRole`, `InviteStatus`, `MemberRole`,
`WorkspaceMemberRole` and `WorkspaceMemberCreateRole` are non-exhaustive and have
`Unknown(String)`. `UserRole`, `MemberRole` and the two workspace roles also know
more roles. Before, one member with a role the SDK did not know made the whole
list fail.

Before:

```rust
fn is_admin(role: UserRole) -> bool {
    match role {
        UserRole::Admin => true,
        UserRole::User
        | UserRole::Developer
        | UserRole::Billing
        | UserRole::ClaudeCodeUser
        | UserRole::Managed => false,
    }
}
```

Now:

```rust
fn is_admin(role: UserRole) -> bool {
    match role {
        UserRole::Admin | UserRole::Owner | UserRole::PrimaryOwner => true,
        _ => false,
    }
}
```

Data residency uses the documented fields:

Before:

```rust
let request = WorkspaceCreateRequest::new("Research")
    .data_residency_inference_geographies(["us"]);
client.admin()?.workspaces().create(request, None).await?;
```

Now:

```rust
let request = WorkspaceCreateRequest::new("Research")
    .data_residency(WorkspaceDataResidency::new().allow_only([InferenceGeo::Us]));
client.admin()?.workspaces().create(request, None).await?;
```

- The old helper is deprecated and sets `allowed_inference_geos`. The
  `inference_geographies` field is deprecated too: the API does not have it.
- These structs have new fields, so struct literals must change. The
  constructors did not: `Invite`, `Workspace`, `WorkspaceDataResidency`,
  `ApiKey`, `InviteCreateRequest`, `WorkspaceCreateRequest`,
  `WorkspaceUpdateRequest`, `UserListParams`, `InviteListParams`,
  `WorkspaceListParams`, `ApiKeyListParams`, `UserDeleteResponse` and
  `InviteDeleteResponse`.
- `WorkspaceApi::delete` and `restore` are deprecated, because the API reference
  has neither. Use `archive`, which cannot be undone.
- Fields that the API never returned or accepted are deprecated on `Workspace`,
  `ApiKey` and their requests, for example `status`, `description` and
  `settings`. Use `workspace.is_archived()` in place of `status`.
- **Silent:** workspace and API key requests no longer send unset fields as
  `null`. Filter values and IDs are encoded, so an email address with a `+` now
  matches.
- `list_all*` returns an error when the API says there is more but gives no
  cursor. Before, it started over from the first page.
- Under API version `2026-10-21` an API key has `scope` and no `workspace_id`.
  `ApiKey::workspace()` answers under both versions.

## User Profiles

Profile calls no longer need a beta header, and the SDK sends one only for policy
attestations, eligibility lists and Google data controls, by itself. Drop
`with_user_profiles()`: the old version leaves out fields such as
`enforcement_status`.

Before:

```rust
let request = UserProfileCreateRequest::new(UserProfileRelationship::External)
    .external_id("customer-42")
    .metadata("plan", "pro");
let profile = client.user_profiles().create(request, None).await?;
println!("{:?}", profile.external_id);
let link = client.user_profiles().create_enrollment_url(&profile.id, None).await?;
println!("{} until {}", link.url, link.expires_at);
```

Now:

```rust
let request = UserProfileCreateRequest::new()
    .external_user_details(ExternalUserDetails::new().reference_id("customer-42"))
    .metadata(HashMap::from([("plan".into(), "pro".into())]));
let profile = client.user_profiles().create(request, None).await?;
println!("{:?}", profile.external_user_details.and_then(|details| details.reference_id));
let action = ActionUrlCreateRequest::new(UserProfileAction::EnrollEndUser);
let link = client.user_profiles().create_action_url(&profile.id, action, None).await?;
println!("{} until {}", link.url.expose_secret(), link.expires_at);
```

- `UserProfileRelationship`, `TrustGrant` and `TrustGrantStatus` are gone, with
  the fields that used them.
- `create_enrollment_url` is still there for Claude Platform on AWS. Its `url` is
  a `SecretString`.
- `UserProfileListParams` has `limit` and `page` in place of `pagination`, and
  `order` is a `SortOrder`. A `Pagination` converts with `.try_into()?`.
- `metadata` is an `Option`, and times are `Timestamp`.
- `UserProfile`, its requests, `UserProfileListParams` and `EnrollmentUrl` no
  longer implement `Eq`. They still implement `PartialEq`.

## Webhooks

`WebhookEventData::workspace_id` is an `Option<String>`. It is `None` in events
about user profiles, external keys and external storage, whose types start with
`user_profile.`, `external_key.` and `external_storage.`. Before, parsing them
failed. Events about agents, deployments, environments, memory stores, sessions
and vaults have a workspace.

## What was checked

`tests/reference_test.rs` sends the example requests from the API reference to a
mock server and compares the method, path, query, beta header and body. It
then reads the example response and checks that no field is lost. The
`Now` code in this guide was compiled once against the crate, and the `Before`
code against 0.6.3. Neither was run against the live service.
