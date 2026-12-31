//! Waiting for a session or a batch keeps to one deadline.

use serde_json::{json, Value};
use std::time::{Duration, Instant};
use threatflux_anthropic_sdk::{AnthropicError, Client, Config};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

const LONG: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug)]
enum Waits {
    Session,
    Batch,
}

impl Waits {
    fn body(self, is_done: bool) -> Value {
        match self {
            Self::Session => {
                let operations: Vec<Value> =
                    serde_json::from_str(include_str!("fixtures/reference/managed_agents.json"))
                        .unwrap();
                let create = operations
                    .into_iter()
                    .find(|operation| operation["operation"] == "sessions.create");
                let mut session = create.unwrap()["response"].take();
                session["status"] = json!(if is_done { "idle" } else { "running" });
                session
            }
            Self::Batch => json!({
                "id": "msgbatch_1", "type": "message_batch",
                "processing_status": if is_done { "ended" } else { "in_progress" },
                "request_counts": {"processing": 0, "succeeded": 1, "errored": 0,
                                   "canceled": 0, "expired": 0},
                "created_at": "2026-12-30T10:00:00Z", "expires_at": "2026-12-31T10:00:00Z",
                "ended_at": null, "archived_at": null, "results_url": null,
                "cancel_initiated_at": null
            }),
        }
    }

    /// Returns what the wait came to, how long it took and how many requests it sent.
    async fn run(
        self,
        response: ResponseTemplate,
        interval: Duration,
        max_wait: Duration,
    ) -> (Result<(), AnthropicError>, Duration, usize) {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(response)
            .mount(&server)
            .await;
        let config = Config::new("sk-ant-test").unwrap();
        let client = Client::new(config.with_base_url(server.uri().parse().unwrap()));
        let start = Instant::now();
        let result = match self {
            Self::Session => {
                let sessions = client.sessions();
                let wait = sessions.wait_until_idle("sesn_1", interval, max_wait);
                wait.await.map(drop)
            }
            Self::Batch => {
                let batches = client.message_batches();
                let wait = batches.wait_for_completion("msgbatch_1", interval, max_wait);
                wait.await.map(drop)
            }
        };
        let requests = server.received_requests().await.unwrap();
        (result, start.elapsed(), requests.len())
    }
}

#[tokio::test]
async fn a_wait_ends_on_time_in_a_slow_read_or_a_long_pause() {
    let max_wait = Duration::from_secs(2);
    for waits in [Waits::Session, Waits::Batch] {
        let response = |is_done| ResponseTemplate::new(200).set_body_json(waits.body(is_done));
        for (case, response, interval) in [
            ("a late answer", response(true).set_delay(LONG), max_wait),
            ("a long interval", response(false), LONG),
            ("the longest interval", response(false), Duration::MAX),
        ] {
            let (result, took, requests) = waits.run(response, interval, max_wait).await;
            let error = result.unwrap_err().to_string();
            assert!(
                error.contains("within timeout"),
                "{waits:?}, {case}: {error}"
            );
            assert!(
                took >= max_wait && took < LONG / 2,
                "{waits:?}, {case}: {took:?}"
            );
            assert_eq!(requests, 1, "{waits:?}, {case}");
        }
    }
}

#[tokio::test]
async fn a_wait_of_zero_sends_nothing_and_an_endless_one_works() {
    for waits in [Waits::Session, Waits::Batch] {
        let done = ResponseTemplate::new(200).set_body_json(waits.body(true));
        let (result, _, requests) = waits.run(done.clone(), LONG, Duration::ZERO).await;
        assert!(result.is_err(), "{waits:?}");
        assert_eq!(requests, 0, "{waits:?}");
        let (result, _, requests) = waits.run(done, LONG, Duration::MAX).await;
        result.unwrap();
        assert_eq!(requests, 1, "{waits:?}");
    }
}

#[tokio::test]
async fn a_failed_read_ends_the_wait_with_its_own_error() {
    for waits in [Waits::Session, Waits::Batch] {
        let refused = ResponseTemplate::new(404).set_body_json(json!({
            "type": "error", "error": {"type": "not_found_error", "message": "no such ID"}
        }));
        let (result, ..) = waits.run(refused, LONG, LONG).await;
        let error = result.unwrap_err().to_string();
        assert!(error.contains("no such ID"), "{waits:?}: {error}");
    }
}
