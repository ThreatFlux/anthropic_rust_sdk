//! What the endpoint groups have in common: authentication, beta headers,
//! path building and paging.

use crate::{
    api::utils::{build_query_path, paginate, TraversalPage},
    client::Client,
    error::{AnthropicError, Result},
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// A group of endpoints that share a key and a set of beta features.
#[derive(Clone)]
pub(crate) struct Resource {
    client: Client,
    admin: bool,
    betas: &'static [&'static str],
}

impl Resource {
    /// Endpoints called with the client's API key.
    pub(crate) fn workspace(client: Client, betas: &'static [&'static str]) -> Self {
        Self {
            client,
            admin: false,
            betas,
        }
    }

    /// Endpoints called with the client's Admin API key.
    pub(crate) fn admin(client: Client, betas: &'static [&'static str]) -> Self {
        Self {
            client,
            admin: true,
            betas,
        }
    }

    pub(crate) fn client(&self) -> &Client {
        &self.client
    }

    /// The caller's options with this group's beta features added.
    pub(crate) fn options(&self, options: Option<RequestOptions>) -> Option<RequestOptions> {
        add_betas(options, self.betas)
    }

    /// Call an endpoint that takes no body.
    pub(crate) async fn request<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        options: Option<RequestOptions>,
    ) -> Result<T> {
        self.call(method, path, None, options).await
    }

    /// Call an endpoint with a JSON body.
    pub(crate) async fn send<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        body: &impl Serialize,
        options: Option<RequestOptions>,
    ) -> Result<T> {
        let body = serde_json::to_value(body)?;
        self.call(method, path, Some(body), options).await
    }

    async fn call<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
        options: Option<RequestOptions>,
    ) -> Result<T> {
        let options = self.options(options);
        if self.admin {
            self.client.request_admin(method, path, body, options).await
        } else {
            self.client.request(method, path, body, options).await
        }
    }

    /// Fetch one page of a list.
    pub(crate) async fn list<T: DeserializeOwned>(
        &self,
        path: &str,
        params: Option<&impl Serialize>,
        options: Option<RequestOptions>,
    ) -> Result<T> {
        let path = with_query(path, params)?;
        self.request(HttpMethod::Get, &path, options).await
    }

    /// Walk a list that continues with a `page` token.
    pub(crate) fn pages<P, T>(
        &self,
        path: String,
        mut params: P,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<T>>
    where
        P: PageParams,
        T: DeserializeOwned + Send + 'static,
    {
        // It would replace the cursor on every request, and fetch one page forever.
        if params.extra().contains_key("page") {
            return Err(AnthropicError::invalid_input(
                "`page` has a field of its own; set that to choose the first page",
            ));
        }
        let first = params.page_mut().take();
        let resource = self.clone();
        paginate(limits, first, move |cursor| {
            *params.page_mut() = cursor;
            let request = with_query(&path, Some(&params));
            let resource = resource.clone();
            let options = options.clone();
            async move {
                let page: TokenPage<T> = resource
                    .request(HttpMethod::Get, &request?, options)
                    .await?;
                Ok(TraversalPage {
                    data: page.data,
                    next_cursor: page.next_page,
                    item_ids: Vec::new(),
                })
            }
        })
    }
}

/// List parameters with a `page` token.
pub(crate) trait PageParams: Serialize + Send + 'static {
    fn page_mut(&mut self) -> &mut Option<String>;

    /// Parameters that the SDK does not model.
    fn extra(&self) -> &HashMap<String, Value>;
}

/// Implement [`PageParams`] for list parameters.
///
/// Those listed under `optional` have no required field, so a plain
/// [`Pagination`](crate::types::Pagination) converts into them.
macro_rules! page_params {
    ($($name:ident),* $(,)? ; optional $($plain:ident),* $(,)?) => {
        $(
            impl crate::api::resource::PageParams for $name {
                fn page_mut(&mut self) -> &mut Option<String> {
                    &mut self.page
                }

                fn extra(&self) -> &std::collections::HashMap<String, serde_json::Value> {
                    &self.extra
                }
            }
        )*
        $(
            impl TryFrom<crate::types::Pagination> for $plain {
                type Error = crate::error::AnthropicError;

                /// `after` becomes the page token. These lists have no
                /// counterpart to `before`, so setting it is an error, as is a
                /// pagination that [`validate`](crate::types::Pagination::validate)
                /// refuses.
                fn try_from(pagination: crate::types::Pagination) -> crate::error::Result<Self> {
                    pagination.validate_forward()?;
                    Ok(Self {
                        limit: pagination.limit,
                        page: pagination.after,
                        ..Self::default()
                    })
                }
            }
        )*
    };
}
pub(crate) use page_params;

/// Add beta features that the caller has not already selected.
pub(crate) fn add_betas(options: Option<RequestOptions>, betas: &[&str]) -> Option<RequestOptions> {
    if betas.is_empty() {
        return options;
    }
    let mut options = options.unwrap_or_default();
    for beta in betas {
        if !options.beta_features.iter().any(|present| present == beta) {
            options = options.with_beta_feature(*beta);
        }
    }
    Some(options)
}

/// Fill the `{}` placeholders of a path with IDs.
///
/// Each ID is percent-encoded and must be a single path segment, so an ID taken
/// from user input cannot address another endpoint.
pub(crate) fn route(template: &str, ids: &[&str]) -> Result<String> {
    let mut pieces = template.split("{}");
    let mut path = pieces.next().unwrap_or_default().to_owned();
    for (id, piece) in ids.iter().zip(pieces.by_ref()) {
        if matches!(*id, "" | "." | "..") {
            return Err(AnthropicError::invalid_input(format!(
                "\"{id}\" is not a usable ID"
            )));
        }
        for byte in id.bytes() {
            if byte.is_ascii_alphanumeric() || b"-_.~:@".contains(&byte) {
                path.push(char::from(byte));
            } else {
                path.push_str(&format!("%{byte:02X}"));
            }
        }
        path.push_str(piece);
    }
    debug_assert!(pieces.next().is_none(), "{template} has more IDs");
    Ok(path)
}

/// Append parameters to a path as a query string.
///
/// A list repeats its name with `[]`, and nested fields go in brackets.
pub(crate) fn with_query(path: &str, params: Option<&impl Serialize>) -> Result<String> {
    let Some(params) = params else {
        return Ok(path.to_owned());
    };
    let mut query = Vec::new();
    if let Value::Object(fields) = serde_json::to_value(params)? {
        for (name, value) in fields {
            push_query(&mut query, name, value);
        }
    }
    Ok(build_query_path(path, query))
}

fn push_query(query: &mut Vec<(String, String)>, name: String, value: Value) {
    match value {
        Value::Null => {}
        Value::String(text) => query.push((name, text)),
        Value::Array(items) => {
            for item in items {
                push_query(query, format!("{name}[]"), item);
            }
        }
        Value::Object(fields) => {
            for (field, value) in fields {
                push_query(query, format!("{name}[{field}]"), value);
            }
        }
        other => query.push((name, other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_stay_inside_their_path_segment() {
        assert_eq!(
            route("/vaults/{}/credentials/{}", &["vlt_1", "a/b?c"]).unwrap(),
            "/vaults/vlt_1/credentials/a%2Fb%3Fc"
        );
        for id in ["", ".", ".."] {
            assert!(route("/vaults/{}", &[id]).is_err());
        }
    }

    #[test]
    fn query_values_follow_the_documented_forms() {
        let params = json!({
            "limit": 5, "user_ids": ["user_1", "user_2"], "created_at[gte]": "2026-12-01",
            "filter": {"kind": "x"}, "page": null
        });
        assert_eq!(
            with_query("/list", Some(&params)).unwrap(),
            "/list?created_at%5Bgte%5D=2026-12-01&filter%5Bkind%5D=x&limit=5\
             &user_ids%5B%5D=user_1&user_ids%5B%5D=user_2"
        );
    }

    #[test]
    fn a_beta_feature_is_added_once() {
        let options = RequestOptions::new().with_managed_agents();
        let betas = [crate::client::beta_headers::MANAGED_AGENTS];
        let options = add_betas(Some(options), &betas).unwrap();
        assert_eq!(options.beta_features, betas);
    }
}
