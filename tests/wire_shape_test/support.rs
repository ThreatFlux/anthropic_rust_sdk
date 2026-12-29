//! A mock server and a look at what was sent to it.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{Client, Config};
use wiremock::{matchers::any, Mock, MockServer, Request, ResponseTemplate};

pub async fn server(response: ResponseTemplate) -> (Client, MockServer) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(response)
        .mount(&server)
        .await;
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_admin_key("sk-ant-admin-test")
        .with_base_url(server.uri().parse().unwrap());
    (Client::new(config), server)
}

pub async fn json_server(body: Value) -> (Client, MockServer) {
    server(ResponseTemplate::new(200).set_body_json(body)).await
}

pub async fn only_request(server: &MockServer) -> Request {
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

pub fn query(request: &Request) -> Vec<(String, String)> {
    let mut query: Vec<_> = request.url.query_pairs().into_owned().collect();
    query.sort();
    query
}

pub fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

pub fn beta(request: &Request) -> Option<&str> {
    let header = request.headers.get("anthropic-beta")?;
    Some(header.to_str().unwrap())
}

pub fn empty_page() -> Value {
    json!({"data": [], "has_more": false, "first_id": null, "last_id": null, "next_page": null})
}
