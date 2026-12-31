//! Bounded ID- and token-cursor contracts.

use super::*;

#[tokio::test]
async fn token_pages_preserve_filters_headers_and_continue_without_has_more() {
    let server = MockServer::start().await;
    mount_file_pages(&server).await;
    let files = client(&server)
        .files()
        .list_all_with_limits(
            FileListParams::new()
                .scope_id("session & one")
                .with_limit(7),
            PaginationLimits::default(),
            Some(
                RequestOptions::new()
                    .with_header("test-traversal", "preserved")
                    .with_files_api()
                    .with_timeout(Duration::from_secs(1))
                    .no_retry(),
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        files
            .iter()
            .map(|file| file.id.as_str())
            .collect::<Vec<_>>(),
        ["f1", "f2", "f3"]
    );
}

#[tokio::test]
async fn current_skill_and_version_token_traversal() {
    let server = MockServer::start().await;
    for (endpoint, first, second) in [
        ("/v1/skills", skill("s1"), skill("s2")),
        (
            "/v1/skills/skl_current/versions",
            version("v1"),
            version("v2"),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .and(query_param("page", "page_next"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data":[second],"next_page":null})),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"data":[first],"next_page":"page_next"})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let api = client(&server).skills_current();
    assert_eq!(
        api.list_all_with_limits(SkillListParams::new(), PaginationLimits::default(), None)
            .await
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        api.list_all_versions_with_limits(
            "skl_current",
            SkillVersionListParams::new(),
            PaginationLimits::default(),
            None
        )
        .await
        .unwrap()
        .len(),
        2
    );
}

#[tokio::test]
async fn model_id_pages_encode_cursors_and_preserve_options() {
    let server = MockServer::start().await;
    for (cursor, next, id, more) in [
        (None, "cursor & one", "m1", true),
        (Some("cursor & one"), "last", "m2", true),
        (Some("last"), "m3", "m3", false),
    ] {
        let mut mock = Mock::given(method("GET"))
            .and(path("/v1/models"))
            .and(query_param("limit", "5"))
            .and(header("test-options", "every-page"));
        if let Some(cursor) = cursor {
            mock = mock.and(query_param("after_id", cursor));
        } else {
            mock = mock.and(|request: &wiremock::Request| {
                request.url.query_pairs().all(|(key, _)| key != "after_id")
            });
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data":[{"id":id,"type":"model","display_name":"Model","created_at":"2026-10-03T00:00:00Z"}],
            "has_more":more,"first_id":id,"last_id":next
        }))).expect(1).mount(&server).await;
    }
    let models = client(&server)
        .models()
        .list_all_with_limits(
            Pagination::new().with_limit(5),
            PaginationLimits::new(3, 3).unwrap(),
            Some(
                RequestOptions::new()
                    .with_header("test-options", "every-page")
                    .no_retry(),
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        models
            .iter()
            .map(|model| model.id.as_str())
            .collect::<Vec<_>>(),
        ["m1", "m2", "m3"]
    );
}

#[tokio::test]
async fn model_invalid_continuation_and_reverse_contract() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/v1/models")).and(query_param("before_id", "start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data":[{"id":"model","type":"model","display_name":"Model","created_at":"2026-10-03T00:00:00Z"}],
            "has_more":true,"first_id":null,"last_id":"must-not-be-used"
        }))).expect(1).mount(&server).await;
    assert!(client(&server)
        .models()
        .list_all_with_limits(
            Pagination::new().with_before("start"),
            PaginationLimits::default(),
            None
        )
        .await
        .is_err());
}

async fn mount_file_pages(server: &MockServer) {
    for (cursor, next, id) in [
        (None, Some("page one&two"), "f1"),
        (Some("page one&two"), Some("page_three"), "f2"),
        (Some("page_three"), None, "f3"),
    ] {
        let mut mock = Mock::given(method("GET"))
            .and(path("/v1/files"))
            .and(query_param("scope_id", "session & one"))
            .and(query_param("limit", "7"))
            .and(header("test-traversal", "preserved"));
        if let Some(cursor) = cursor {
            mock = mock.and(query_param("page", cursor));
        } else {
            mock = mock.and(|request: &wiremock::Request| {
                request.url.query_pairs().all(|(key, _)| key != "page")
            });
        }
        mock.respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data":[file(id)],"next_page":next})),
        )
        .expect(1)
        .mount(server)
        .await;
    }
}

#[tokio::test]
async fn a_plain_pagination_becomes_token_parameters_or_an_error() {
    use threatflux_anthropic_sdk::models::{
        managed_agents::VaultListParams, organization::PluginListParams,
        user_profile::UserProfileListParams,
    };
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": [], "next_page": null})),
        )
        .mount(&server)
        .await;
    let vaults = client(&server).vaults();
    let list = |pagination: Pagination| {
        let vaults = vaults.clone();
        async move {
            let params = VaultListParams::try_from(pagination).map_err(|e| e.to_string())?;
            let page = vaults.list(Some(params), None).await;
            page.map_err(|e| e.to_string())
        }
    };

    let before = || Pagination::new().with_before("cursor");
    let error = list(before()).await.unwrap_err();
    assert!(error.contains("pages forward only"), "{error}");
    for refused in [
        before().with_after("page_2"),
        Pagination::new().with_after(""),
        Pagination::new().with_limit(0),
    ] {
        list(refused).await.unwrap_err();
    }
    assert!(UserProfileListParams::try_from(before()).is_err());
    assert!(PluginListParams::try_from(before()).is_err());
    assert!(server.received_requests().await.unwrap().is_empty());

    list(Pagination::new().with_limit(5).with_after("page_2"))
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    let query: Vec<_> = requests[0].url.query_pairs().into_owned().collect();
    let expected = [("limit", "5"), ("page", "page_2")];
    assert_eq!(query, expected.map(|(k, v)| (k.to_owned(), v.to_owned())));
}
