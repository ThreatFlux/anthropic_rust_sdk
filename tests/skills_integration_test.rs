use serde_json::json;
use std::time::Duration;
use threatflux_anthropic_sdk::{
    models::skill::{
        SkillCreateRequest, SkillFileUpload, SkillListParams, SkillVersionCreateRequest,
        SkillVersionListParams,
    },
    AnthropicError, Client, Config, RequestOptions,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use wiremock::{
    matchers::{method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

fn setup_client(mock_server: &MockServer) -> Client {
    let config = Config::new("test-key")
        .unwrap()
        .with_base_url(mock_server.uri().parse().unwrap());
    Client::new(config)
}

fn sample_skill_payload() -> serde_json::Value {
    json!({
        "type": "skill",
        "id": "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE",
        "display_title": "Meeting notes skill",
        "created_at": "2026-02-20T16:00:00Z",
        "updated_at": "2026-02-20T16:00:00Z",
        "latest_version": "1723500000",
        "source": "custom"
    })
}

fn sample_skill_version_payload() -> serde_json::Value {
    json!({
        "type": "skill_version",
        "id": "skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE",
        "skill_id": "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE",
        "version": "1723500000",
        "name": "meeting-notes",
        "description": "Summarizes notes from uploaded meeting transcripts.",
        "directory": "meeting-notes",
        "created_at": "2026-02-20T16:05:00Z"
    })
}

#[tokio::test]
async fn test_list_skills_uses_beta_header_and_query_params() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills"))
        .and(query_param("limit", "5"))
        .and(query_param("page", "page_1"))
        .and(query_param("source", "custom"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [sample_skill_payload()],
            "has_more": false
        })))
        .mount(&mock_server)
        .await;

    let client = setup_client(&mock_server);
    let params = SkillListParams::new()
        .with_limit(5)
        .with_page("page_1")
        .with_source("custom");

    let response = client.skills().list(Some(params), None).await.unwrap();

    assert_eq!(response.data.len(), 1);
    assert_eq!(response.data[0].id, "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE");
    assert_eq!(response.data[0].source.as_deref(), Some("custom"));

    let requests = mock_server.received_requests().await.unwrap();
    let beta_header = requests[0]
        .headers
        .get("anthropic-beta")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(beta_header.contains("skills-2025-10-02"));
}

#[tokio::test]
async fn test_get_and_delete_skill_parse_reference_payloads() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(sample_skill_payload()))
        .mount(&mock_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "skill_deleted",
            "id": "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE"
        })))
        .mount(&mock_server)
        .await;

    let client = setup_client(&mock_server);

    let skill = client
        .skills()
        .get("skl_01DP8V5D1N6V3Q6N57V8Q9W0XE", None)
        .await
        .unwrap();
    assert_eq!(skill.object_type.as_deref(), Some("skill"));

    let deleted = client
        .skills()
        .delete("skl_01DP8V5D1N6V3Q6N57V8Q9W0XE", None)
        .await
        .unwrap();
    assert_eq!(deleted.object_type.as_deref(), Some("skill_deleted"));
}

#[tokio::test]
async fn test_create_skill_multipart_upload() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/skills"))
        .respond_with(ResponseTemplate::new(200).set_body_json(sample_skill_payload()))
        .mount(&mock_server)
        .await;

    let client = setup_client(&mock_server);
    let request = SkillCreateRequest::new()
        .display_title("Meeting notes skill")
        .add_file(SkillFileUpload::new(
            "meeting-notes/SKILL.md",
            b"# Meeting notes\nThis is a test skill.".to_vec(),
            "text/markdown",
        ));

    let skill = client.skills().create(request, None).await.unwrap();
    assert_eq!(skill.id, "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE");

    let requests = mock_server.received_requests().await.unwrap();
    let beta_header = requests[0]
        .headers
        .get("anthropic-beta")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(beta_header.contains("skills-2025-10-02"));
}

#[tokio::test]
async fn test_list_and_get_skill_versions() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE/versions"))
        .and(query_param("limit", "10"))
        .and(query_param("page", "page_2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [sample_skill_version_payload()],
            "has_more": false
        })))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path(
            "/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE/versions/skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(sample_skill_version_payload()))
        .mount(&mock_server)
        .await;

    let client = setup_client(&mock_server);

    let params = SkillVersionListParams::new()
        .with_limit(10)
        .with_page("page_2");
    let versions = client
        .skills()
        .list_versions("skl_01DP8V5D1N6V3Q6N57V8Q9W0XE", Some(params), None)
        .await
        .unwrap();

    assert_eq!(versions.data.len(), 1);
    assert_eq!(
        versions.data[0].object_type.as_deref(),
        Some("skill_version")
    );

    let version = client
        .skills()
        .get_version(
            "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE",
            "skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE",
            None,
        )
        .await
        .unwrap();
    assert_eq!(version.version.as_deref(), Some("1723500000"));
}

#[tokio::test]
async fn test_create_and_delete_skill_version() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(sample_skill_version_payload()))
        .mount(&mock_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(
            "/v1/skills/skl_01DP8V5D1N6V3Q6N57V8Q9W0XE/versions/skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "skill_version_deleted",
            "id": "skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE"
        })))
        .mount(&mock_server)
        .await;

    let client = setup_client(&mock_server);
    let request = SkillVersionCreateRequest::new().add_file(SkillFileUpload::new(
        "meeting-notes/SKILL.md",
        b"# Meeting notes\nVersion 2".to_vec(),
        "text/markdown",
    ));

    let version = client
        .skills()
        .create_version("skl_01DP8V5D1N6V3Q6N57V8Q9W0XE", request, None)
        .await
        .unwrap();
    assert_eq!(version.id, "skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE");

    let deleted = client
        .skills()
        .delete_version(
            "skl_01DP8V5D1N6V3Q6N57V8Q9W0XE",
            "skv_01HQ8V5D1N6V3Q6N57V8Q9W0XE",
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        deleted.object_type.as_deref(),
        Some("skill_version_deleted")
    );
}

#[tokio::test]
async fn test_download_legacy_version_sends_beta_header_and_reports_errors() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/skills/skl_1/versions/1723500000/content"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"PK".to_vec()))
        .mount(&mock_server)
        .await;

    let api = setup_client(&mock_server).skills_legacy();
    let archive = api.download_version("skl_1", "1723500000", None).await;
    assert_eq!(archive.unwrap(), b"PK");
    assert!(api.download_version("skl_1", "0", None).await.is_err());

    let requests = mock_server.received_requests().await.unwrap();
    assert_eq!(requests[0].headers["anthropic-beta"], "skills-2025-10-02");
}

/// A client whose server promises more of a 200 response than it sends.
async fn truncating_client(body: &'static str) -> Client {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = socket.read(&mut [0; 8192]).await;
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 500\r\n\r\n";
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(body.as_bytes()).await;
        }
    });
    let config = Config::new("sk-ant-test-key").unwrap();
    Client::new(config.with_base_url(uri.parse().unwrap()))
}

#[tokio::test]
async fn a_delete_whose_response_breaks_off_is_an_error() {
    for body in ["", r#"{"id":"skl_1","#] {
        let skills = truncating_client(body).await.skills();
        let error = skills.delete("skl_1", None).await.unwrap_err();
        assert!(matches!(error, AnthropicError::Http(_)), "{error}");
        let error = skills
            .delete_version("skl_1", "skv_1", None)
            .await
            .unwrap_err();
        assert!(matches!(error, AnthropicError::Http(_)), "{error}");
    }
}

#[tokio::test]
async fn an_empty_204_is_a_successful_delete() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .expect(2)
        .mount(&server)
        .await;
    let config = Config::new("sk-ant-test-key").unwrap();
    let skills = Client::new(config.with_base_url(server.uri().parse().unwrap())).skills();
    let deleted = skills.delete("skl_1", None).await.unwrap();
    assert_eq!(deleted.id, "skl_1");
    assert_eq!(deleted.object_type.as_deref(), Some("skill_deleted"));
    let deleted = skills.delete_version("skl_1", "skv_1", None).await.unwrap();
    assert_eq!(deleted.id, "skv_1");
    assert_eq!(
        deleted.object_type.as_deref(),
        Some("skill_version_deleted")
    );
}

/// A client with a timeout of one second whose server sends its response body one
/// byte every 100 ms, which takes longer than that.
async fn trickling_client(body: &'static str) -> Client {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let _ = socket.read(&mut [0; 8192]).await;
                let head = format!(
                    "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                for byte in body.as_bytes().chunks(1) {
                    if socket.write_all(byte).await.is_err() {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            });
        }
    });
    let config = Config::new("sk-ant-test-key")
        .unwrap()
        .with_base_url(uri.parse().unwrap())
        .with_timeout(Duration::from_secs(1));
    Client::new(config)
}

#[tokio::test]
async fn a_delete_must_finish_within_the_configured_timeout() {
    let skills = trickling_client(r#"{"id":"deleted"}"#).await.skills();
    let timed_out = |error: AnthropicError| {
        let AnthropicError::Http(error) = error else {
            panic!("not a transport error: {error}");
        };
        assert!(error.is_timeout(), "{error}");
    };
    timed_out(skills.delete("skl_1", None).await.unwrap_err());
    let version = skills.delete_version("skl_1", "skv_1", None).await;
    timed_out(version.unwrap_err());

    // A timeout of the request itself still replaces the configured one.
    let longer = || Some(RequestOptions::new().with_timeout(Duration::from_secs(30)));
    let deleted = skills.delete("skl_1", longer()).await.unwrap();
    assert_eq!(deleted.id, "deleted");
    let version = skills.delete_version("skl_1", "skv_1", longer()).await;
    assert_eq!(version.unwrap().id, "deleted");
}
