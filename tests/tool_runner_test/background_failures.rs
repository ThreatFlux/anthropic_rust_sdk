use super::{background::*, *};
use threatflux_anthropic_sdk::{tool_runner::ToolRunnerResult, Result};
use tokio::{sync::Notify, task::JoinError};

/// How the background call of `run_with_late_call` ends.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Error,
    TooLong,
    Panic,
}
impl End {
    fn reach(self) -> Result<ToolResultContent> {
        match self {
            Self::Error => Err(AnthropicError::invalid_input("private callback detail")),
            Self::TooLong => Ok(ToolResultContent::Text("built".repeat(100))),
            Self::Panic => panic!("the build panicked"),
        }
    }
}

/// `build` runs in the background and ends while the second request is under
/// way. The response to that request then calls `lookup`.
async fn run_with_late_call(
    end: End,
    policy: CallbackErrorPolicy,
    lookups: Arc<AtomicUsize>,
) -> std::result::Result<ToolRunnerResult, JoinError> {
    let server = MockServer::start().await;
    let requested = Arc::new(Notify::new());
    let (second, turn) = (requested.clone(), AtomicUsize::new(0));
    Mock::given(method("POST"))
        .respond_with(move |_: &Request| {
            let body = match turn.fetch_add(1, Ordering::SeqCst) {
                0 => call("a", "build"),
                1 => {
                    second.notify_one();
                    call("b", "lookup")
                }
                _ => text("done"),
            };
            // Leaves the build the time to end before the runner has the response.
            ResponseTemplate::new(200)
                .set_body_json(body)
                .set_delay(Duration::from_millis(200))
        })
        .mount(&server)
        .await;
    let mut registry = build_registry(move |_| {
        let requested = requested.clone();
        async move {
            requested.notified().await;
            end.reach()
        }
    });
    registry
        .register_typed::<Input, _, _>(tool("lookup"), move |_| {
            lookups.fetch_add(1, Ordering::SeqCst);
            async { Ok(ToolResultContent::Text("found".into())) }
        })
        .unwrap();
    let mut options = ToolRunnerOptions::default();
    options.max_result_bytes = 100;
    options.callback_errors = policy;
    let runner = runner(&server, registry, options);
    tokio::spawn(async move { runner.run(request(), None).await }).await
}

#[tokio::test]
async fn no_call_starts_after_a_background_call_ended_the_run() {
    for (end, termination) in [
        (End::Error, ToolRunnerTermination::CallbackFailed),
        (End::TooLong, ToolRunnerTermination::ResultLimit),
    ] {
        let lookups = Arc::new(AtomicUsize::new(0));
        let result = run_with_late_call(end, CallbackErrorPolicy::Stop, lookups.clone())
            .await
            .unwrap();
        assert_eq!(result.termination, termination);
        assert!(result.error.is_some());
        assert_eq!(result.responses.len(), 2);
        assert_eq!(result.started_calls, ["a"]);
        assert_eq!(lookups.load(Ordering::SeqCst), 0);
        assert!(result.completed_calls.is_empty());
        assert_eq!(last_message(&result), json!([stopped("a")]));
    }
}

#[tokio::test]
async fn a_sanitized_background_error_lets_the_next_call_start() {
    let lookups = Arc::new(AtomicUsize::new(0));
    let policy = CallbackErrorPolicy::ReturnSanitizedError;
    let result = run_with_late_call(End::Error, policy, lookups.clone())
        .await
        .unwrap();
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.started_calls, ["a", "b"]);
    assert_eq!(lookups.load(Ordering::SeqCst), 1);
    assert_eq!(result.completed_calls, ["b", "a"]);
}

#[tokio::test]
async fn a_panic_in_a_background_call_reaches_the_caller_before_another_call_starts() {
    let lookups = Arc::new(AtomicUsize::new(0));
    let ended = run_with_late_call(End::Panic, CallbackErrorPolicy::Stop, lookups.clone()).await;
    let panic = ended.unwrap_err().into_panic();
    assert_eq!(panic.downcast_ref(), Some(&"the build panicked"));
    assert_eq!(lookups.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_failure_keeps_queued_background_calls_from_starting() {
    let server = MockServer::start().await;
    let calls = ["a", "b"].map(|id| tool_call(id, "build", json!({"value": 1})));
    let responses = vec![response(calls.into(), Some("tool_use")), text("They run.")];
    sequence(&server, responses).await;
    let registry = build_registry(|_| async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        End::Error.reach()
    });
    let result = runner(&server, registry, ToolRunnerOptions::default())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::CallbackFailed);
    assert_eq!(result.started_calls, ["a"]);
    assert_eq!(last_message(&result), json!([stopped("a"), stopped("b")]));
}
