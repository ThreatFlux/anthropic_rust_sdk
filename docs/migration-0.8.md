# Migrating to the 0.8 API

Version 0.8 sends `anthropic-version: 2026-10-21` by default, the latest stable
version of the API. Until 0.7 the default was `2023-06-01`.

The change was tested against mock servers and the examples of the published API
reference. It was not tried against the live service.

## Keep the older version

One line on the configuration keeps the requests and responses of 0.7:

```rust
use threatflux_anthropic_sdk::{ApiVersion, Client, Config, Result};

fn client_for_older_version(api_key: &str) -> Result<Client> {
    Client::try_new(Config::new(api_key)?.with_api_version(ApiVersion::V2023_06_01))
}
```

`OAuthAdminClient` takes the version from its own configuration:

```rust
use threatflux_anthropic_sdk::{ApiVersion, OAuthAdminClient, OAuthConfig, Result};

fn admin_for_older_version(token: &str) -> Result<OAuthAdminClient> {
    let mut config = OAuthConfig::default();
    config.api_version = ApiVersion::V2023_06_01;
    OAuthAdminClient::new(token, config)
}
```

For a single request, use
`RequestOptions::new().with_header("anthropic-version", "2023-06-01")`.

Stay on the older version when you depend on `temperature`, `top_p` or `top_k`, or
when the server behind your base URL does not have the new one. Amazon Bedrock has
it only for Claude 4.7 and later models.

## What changes with the new default

None of this is reported by the compiler:

- **Sampling parameters.** `2026-10-21` has no `temperature`, `top_p` or `top_k`
  for any model. A request or batch item that sets one returns `InvalidInput` before
  anything is sent. Remove the value, or keep the older version: no other setting
  replaces it.
- **Presets.** `creative()`, `analytical()`, `code_generation()` and
  `conversational()` still work. Their `temperature` and `top_p`, which went only to
  older models such as Claude Sonnet 4.6, are left out. To send them, keep the older
  version.
- **Documents and citations.** A document block directly in an assistant message, or
  citations on a text block in a user message, returns `InvalidInput`. Send documents
  in user messages.
- **API keys.** `ApiKey::workspace_id` is `None` for every key. `ApiKey::workspace()`
  works with both versions. Under the new one it returns an ID for a key of the
  default workspace too, so `None` means a key of the organization.
- **Responses you read as JSON.** Some administration and analytics fields have only
  their new names, such as `role_ids` for the `roles` of an RBAC group. The types of
  this SDK read the new names already. Anthropic's
  [migration guide](https://platform.claude.com/docs/en/api/migration-2026-10-21)
  lists them.

## What the compiler reports

`MessageRequest` has a new field, `preset_sampling`. It records which sampling
values came from a preset and is not sent. A struct literal must set it;
`MessageRequest::new` and the builders are unchanged.
