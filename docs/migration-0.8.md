# Migrating to the 0.8 API

Version 0.8 sends `anthropic-version: 2026-10-21` by default, the latest stable
version of the API. Until 0.7 the default was `2023-06-01`.

The change was tested against mock servers and the examples of the published API
reference. It was not tried against the live service.

## Keep the older version

One line on the configuration keeps the requests and responses of 0.7. Your code
may still need the change under [What the compiler reports](#what-the-compiler-reports):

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

The compiler reports none of this:

- **Sampling parameters.** `2026-10-21` has no `temperature`, `top_p` or `top_k`
  for any model. A request or batch item that sets one returns `InvalidInput` before
  anything is sent. Remove the value, or keep the older version: no other setting
  replaces it.
- **Presets.** `creative()`, `analytical()`, `code_generation()` and
  `conversational()` work as before, without their `temperature` and `top_p`. Those went
  only to older models such as Claude Sonnet 4.6. To send them, keep the older version.
- **Built presets.** The values of a preset are in `MessageRequest::preset_sampling`, and
  `temperature` and `top_p` are `None` unless you set them. This holds under both
  versions. To remove the values of a preset from a built request, reset
  `preset_sampling`.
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

`MessageRequest` has a new field, `preset_sampling`. A struct literal must set it,
whichever API version you use: `preset_sampling: PresetSampling::default()`.
`MessageRequest::new` and the builders set it for you.

The client never sends the field, but a request that you serialize yourself has it when
a preset set it, so that a saved request can be restored. The API does not accept it.
If you send that JSON without this SDK's client, take `preset_sampling` out first:

- Under `2026-10-21`, discard it.
- Under `2023-06-01`, move its `temperature` and `top_p` to the top level, each only
  if the request does not have that value already. Discard them if the request now
  names a model that rejects sampling values, such as Claude Haiku 5.5.
