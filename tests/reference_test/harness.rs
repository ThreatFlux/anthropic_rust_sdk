//! Plays a documented exchange against a typed method.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{cell::Cell, collections::HashMap, fmt::Debug, future::Future, sync::OnceLock};
use threatflux_anthropic_sdk::{Client, Config, Result};
use wiremock::{matchers::any, Mock, MockServer, Request, ResponseTemplate};

/// One request and its response, taken from the examples in the API reference.
#[derive(Deserialize)]
pub struct Exchange {
    operation: String,
    method: String,
    path: String,
    #[serde(default)]
    query: Vec<(String, String)>,
    #[serde(default)]
    beta: Vec<String>,
    request: Option<Value>,
    #[serde(default)]
    response: Value,
}

fn exchange(operation: &str) -> &'static Exchange {
    static ALL: OnceLock<HashMap<String, Exchange>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        [
            include_str!("../fixtures/reference/managed_agents.json"),
            include_str!("../fixtures/reference/research.json"),
            include_str!("../fixtures/reference/organization.json"),
            include_str!("../fixtures/reference/admin_core.json"),
            include_str!("../fixtures/reference/compliance.json"),
            include_str!("../fixtures/reference/user_profiles.json"),
        ]
        .into_iter()
        .flat_map(|text| serde_json::from_str::<Vec<Exchange>>(text).unwrap())
        .map(|exchange| (exchange.operation.clone(), exchange))
        .collect()
    });
    all.get(operation)
        .unwrap_or_else(|| panic!("no exchange named {operation}"))
}

/// Read a documented request into the type that the method takes. An example
/// without a body stands for a request without any optional field.
pub fn typed<T: DeserializeOwned>(json: &Value) -> T {
    let json = if json.is_null() { &json!({}) } else { json };
    serde_json::from_value(json.clone()).unwrap_or_else(|error| panic!("{error}: {json}"))
}

/// Call a method and compare what went over the wire with the documentation:
/// method, path, query, beta header, body, and a response that the types read
/// completely.
pub async fn check<T, F>(operation: &str, call: impl FnOnce(Client, &'static Value) -> F)
where
    T: Serialize + Debug,
    F: Future<Output = Result<T>>,
{
    let documented = exchange(operation);
    let response = ResponseTemplate::new(200).set_body_json(&documented.response);
    let body = documented.request.as_ref().unwrap_or(&Value::Null);
    let (result, request) = play(response, |client| call(client, body)).await;
    check_request(documented, &request);
    check_value(documented, &result, &documented.response);
}

/// Call a method whose example has a query, which the call gets as JSON.
pub async fn check_with_query<T, F>(operation: &str, call: impl FnOnce(Client, Value) -> F)
where
    T: Serialize + Debug,
    F: Future<Output = Result<T>>,
{
    let mut params = json!({});
    for (name, value) in &exchange(operation).query {
        let typed = serde_json::from_str(value).unwrap_or_else(|_| json!(value));
        match name.strip_suffix("[]") {
            Some(list) if params[list].is_null() => params[list] = json!([value]),
            Some(list) => params[list].as_array_mut().unwrap().push(json!(value)),
            None => params[name] = typed,
        }
    }
    check(operation, |client, _| call(client, params)).await;
}

/// Call a method that does not return a documented JSON value, and compare only
/// the request. The response body is `content`.
pub async fn check_sent<T, F>(
    operation: &str,
    content: &'static [u8],
    call: impl FnOnce(Client) -> F,
) -> T
where
    F: Future<Output = Result<T>>,
{
    let response = ResponseTemplate::new(200).set_body_bytes(content);
    let (result, request) = play(response, call).await;
    check_request(exchange(operation), &request);
    result
}

/// Call a streaming method. The documented event arrives as the only one.
pub async fn check_stream<T, S, F>(operation: &str, call: impl FnOnce(Client) -> F)
where
    T: Serialize + Debug,
    S: futures::Stream<Item = Result<T>> + Unpin,
    F: Future<Output = Result<S>>,
{
    let documented = exchange(operation);
    let event = format!("event: message\ndata: {}\n\n", documented.response);
    let response = ResponseTemplate::new(200).set_body_raw(event, "text/event-stream");
    let (mut stream, request) = play(response, call).await;
    check_request(documented, &request);
    let event = futures::StreamExt::next(&mut stream).await.unwrap();
    check_value(documented, &event.unwrap(), &documented.response);
}

thread_local! {
    /// The server and client of the running test, which has a thread of its own.
    /// Setting up TLS for every exchange would take most of the time.
    static SETUP: Cell<Option<(MockServer, Client)>> = const { Cell::new(None) };
}

async fn play<T, F>(response: ResponseTemplate, call: impl FnOnce(Client) -> F) -> (T, Request)
where
    F: Future<Output = Result<T>>,
{
    let (server, client) = match SETUP.take() {
        Some(setup) => setup,
        None => {
            let server = MockServer::start().await;
            let config = Config::new("sk-ant-test")
                .unwrap()
                .with_admin_key("sk-ant-admin-test")
                .with_base_url(server.uri().parse().unwrap());
            (server, Client::new(config))
        }
    };
    server.reset().await;
    Mock::given(any())
        .respond_with(response)
        .mount(&server)
        .await;
    let result = call(client.clone()).await.unwrap();
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    SETUP.set(Some((server, client)));
    (result, requests.remove(0))
}

fn check_request(documented: &Exchange, request: &Request) {
    let operation = &documented.operation;
    assert_eq!(request.method.as_str(), documented.method, "{operation}");
    assert_eq!(request.url.path(), documented.path, "{operation}");

    let mut query: Vec<_> = request.url.query_pairs().into_owned().collect();
    let mut expected = documented.query.clone();
    query.sort();
    expected.sort();
    assert_eq!(query, expected, "{operation}");

    let beta = request.headers.get("anthropic-beta");
    let beta = beta.map(|value| value.to_str().unwrap().split(',').collect::<Vec<_>>());
    assert_eq!(beta.unwrap_or_default(), documented.beta, "{operation}");

    if let Some(body) = &documented.request {
        let sent: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(&sent, body, "{operation}");
    }
}

fn check_value(documented: &Exchange, value: &(impl Serialize + Debug), response: &Value) {
    let operation = &documented.operation;
    let read = without_nulls(&serde_json::to_value(value).unwrap());
    assert_eq!(read, without_nulls(response), "{operation}");

    // `Unknown` and `extra` hold what the SDK has no type for. Only constant
    // `type` fields and these page-level fields belong there.
    let debug = format!("{value:?}");
    assert!(!debug.contains("Unknown("), "{operation}: {debug}");
    for extra in debug.split("extra: {").skip(1) {
        let fields = extra.split('}').next().unwrap();
        for field in fields.split(", ").filter(|field| !field.is_empty()) {
            let name = field.split(':').next().unwrap().trim_matches('"');
            let known = ["type", "has_more", "organization_id"].contains(&name);
            assert!(known, "{operation}: {fields}");
        }
    }
}

/// The SDK reads `null` and a missing field alike, and writes numbers as the
/// type that the field has.
fn without_nulls(value: &Value) -> Value {
    match value {
        Value::Object(fields) => fields
            .iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(name, value)| (name.clone(), without_nulls(value)))
            .collect(),
        Value::Array(items) => items.iter().map(without_nulls).collect(),
        Value::Number(number) => number.as_f64().into(),
        other => other.clone(),
    }
}
