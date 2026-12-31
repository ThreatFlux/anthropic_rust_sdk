use super::{background::*, *};
use threatflux_anthropic_sdk::{tool_runner::ToolRunnerResult, Result};
use tokio::{
    sync::{Barrier, Notify},
    task::JoinError,
};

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

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

/// `build` runs in the background and ends while the second request is under
/// way. The response to that request then calls `lookup`.
async fn run_with_late_call(
    end: End,
    policy: CallbackErrorPolicy,
    lookups: Arc<AtomicUsize>,
) -> std::result::Result<ToolRunnerResult, JoinError> {
    let mut options = ToolRunnerOptions::default();
    options.callback_errors = policy;
    let cancellation = ToolRunnerCancellation::new();
    run_with_second(ok(call("b", "lookup")), end, options, lookups, cancellation).await
}

async fn run_with_second(
    second: ResponseTemplate,
    end: End,
    mut options: ToolRunnerOptions,
    lookups: Arc<AtomicUsize>,
    cancellation: ToolRunnerCancellation,
) -> std::result::Result<ToolRunnerResult, JoinError> {
    let server = MockServer::start().await;
    let requested = Arc::new(Notify::new());
    let (notify, turn) = (requested.clone(), AtomicUsize::new(0));
    Mock::given(method("POST"))
        .respond_with(move |_: &Request| {
            match turn.fetch_add(1, Ordering::SeqCst) {
                0 => ok(call("a", "build")),
                1 => {
                    notify.notify_one();
                    // Leaves the build the time to end before the response is there.
                    second.clone().set_delay(Duration::from_millis(500))
                }
                _ => ok(text("done")),
            }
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
    options.max_result_bytes = 100;
    let runner = runner(&server, registry, options).with_cancellation(cancellation);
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
        assert_eq!(
            last_message(&result),
            json!([stopped("a"), unstarted("b", "lookup")])
        );
        assert_every_call_is_answered(&result, "late call");
    }
}

/// What the second request can meet while the build fails.
fn other_ends() -> [(&'static str, ResponseTemplate); 6] {
    let cut = vec![json!({"type":"text","text":"The"})];
    let refused = json!({"type":"error","error":{"type":"invalid_request_error","message":"no"}});
    let refused = ResponseTemplate::new(400).set_body_json(refused);
    [
        ("max_tokens", ok(response(cut, Some("max_tokens")))),
        ("transport", refused),
        ("invalid call", ok(call("b", "unknown"))),
        ("wait", ok(wait("w", json!({})))),
        ("timeout", ok(text("done"))),
        ("cancelled", ok(text("done"))),
    ]
}

/// Whatever else ends the run, the caller learns that the build failed first.
#[tokio::test]
async fn a_background_error_outlives_another_end_of_the_run() {
    for (case, second) in other_ends() {
        let mut options = ToolRunnerOptions::default();
        if case == "timeout" {
            options.overall_timeout = Duration::from_millis(300);
        }
        let cancellation = ToolRunnerCancellation::new();
        if case == "cancelled" {
            let token = cancellation.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(300)).await;
                token.cancel();
            });
        }
        let lookups = Arc::default();
        let result = run_with_second(second, End::Error, options, lookups, cancellation)
            .await
            .unwrap();
        let expected = match case {
            "cancelled" => ToolRunnerTermination::Cancelled,
            _ => ToolRunnerTermination::CallbackFailed,
        };
        assert_eq!(result.termination, expected, "{case}");
        let error = result.error.as_ref().expect(case).to_string();
        assert!(error.contains("private callback detail"), "{case}: {error}");
        let received = match case {
            "max_tokens" | "invalid call" | "wait" => 2,
            _ => 1,
        };
        assert_eq!(result.responses.len(), received, "{case}");
        let history = match case {
            "wait" => json!([tool_result("w", "A result arrived."), stopped("a")]),
            "invalid call" => json!([stopped("a"), unstarted("b", "unknown")]),
            _ => json!([stopped("a")]),
        };
        assert_eq!(last_message(&result), history, "{case}");
        assert_every_call_is_answered(&result, case);
    }
}

#[tokio::test]
async fn a_wait_is_answered_whatever_ends_the_run() {
    let waiting = || tool_call("w", "wait", json!({}));
    let beside = |name| {
        let other = tool_call("b", name, json!({"value": 1}));
        response(vec![other, waiting()], Some("tool_use"))
    };
    let cases = [
        (
            response(vec![waiting()], Some("max_tokens")),
            ToolRunnerTermination::MaxTokens,
        ),
        (beside("build"), ToolRunnerTermination::CallLimit),
        (beside("unknown"), ToolRunnerTermination::InvalidToolCall),
    ];
    for (second, termination) in cases {
        let server = MockServer::start().await;
        sequence(&server, vec![call("a", "build"), second]).await;
        let registry = build_registry(|_| futures::future::pending());
        let mut options = ToolRunnerOptions::default();
        if termination == ToolRunnerTermination::CallLimit {
            options.max_tool_calls = 1;
        }
        let result = runner(&server, registry, options)
            .run(request(), None)
            .await;
        assert_eq!(result.started_calls, ["a"]);
        let mut history = vec![tool_result("w", "A result arrived."), stopped("a")];
        match termination {
            ToolRunnerTermination::CallLimit => history.push(unstarted("b", "build")),
            ToolRunnerTermination::InvalidToolCall => history.push(unstarted("b", "unknown")),
            _ => {}
        }
        assert_eq!(result.termination, termination);
        assert_eq!(last_message(&result), json!(history));
        assert_every_call_is_answered(&result, "wait");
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
async fn a_panic_after_another_failure_still_reaches_the_caller() {
    let server = MockServer::start().await;
    let calls = (1..=3).map(|n| tool_call(&n.to_string(), "build", json!({"value": n})));
    let first = response(calls.collect(), Some("tool_use"));
    // The second request opens the barrier for the two calls that fit.
    let barrier = Arc::new(Barrier::new(3));
    let (requested, turn) = (barrier.clone(), AtomicUsize::new(0));
    Mock::given(method("POST"))
        .respond_with(move |_: &Request| {
            if turn.fetch_add(1, Ordering::SeqCst) == 0 {
                return ok(first.clone());
            }
            let requested = requested.clone();
            tokio::spawn(async move { requested.wait().await });
            ok(text("done")).set_delay(Duration::from_millis(500))
        })
        .mount(&server)
        .await;
    let starts = Arc::new(AtomicUsize::new(0));
    let started = starts.clone();
    let registry = build_registry(move |input: Input| {
        started.fetch_add(1, Ordering::SeqCst);
        let barrier = barrier.clone();
        async move {
            barrier.wait().await;
            if input.value == 1 {
                return End::Error.reach();
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
            End::Panic.reach()
        }
    });
    let mut options = ToolRunnerOptions::default();
    options.max_parallel_calls = 2;
    let runner = runner(&server, registry, options);
    let ended = tokio::spawn(async move { runner.run(request(), None).await }).await;
    let panic = ended.unwrap_err().into_panic();
    assert_eq!(panic.downcast_ref(), Some(&"the build panicked"));
    assert_eq!(starts.load(Ordering::SeqCst), 2);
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
    // What A did is unknown. B did nothing.
    let history = json!([stopped("a"), unstarted("b", "build")]);
    assert_eq!(last_message(&result), history);
    assert_one_final_result(&result, "a");
    assert_one_final_result(&result, "b");
}

/// The run ends while A has the only slot and B still waits for it, in the turn
/// of the calls or in a later one.
#[tokio::test]
async fn a_queued_background_call_is_told_apart_from_a_running_one() {
    for later_turn in [false, true] {
        let server = MockServer::start().await;
        let calls = ["a", "b"].map(|id| tool_call(id, "build", json!({"value": 1})));
        let mut responses = vec![response(calls.into(), Some("tool_use"))];
        if later_turn {
            responses.push(call("c", "lookup"));
        }
        sequence(&server, responses).await;
        let mut registry = build_registry(|_| futures::future::pending());
        registry
            .register_typed::<Input, _, _>(tool("lookup"), |_| async {
                Ok(ToolResultContent::Text("found".into()))
            })
            .unwrap();
        let mut options = ToolRunnerOptions::default();
        options.max_turns = if later_turn { 2 } else { 1 };
        // The lookup of the later turn waits for the slot too.
        options.overall_timeout = Duration::from_millis(500);
        let result = runner(&server, registry, options)
            .run(request(), None)
            .await;
        assert_eq!(result.started_calls, ["a"]);
        let mut history = vec![stopped("a"), unstarted("b", "build")];
        if later_turn {
            assert_eq!(result.termination, ToolRunnerTermination::OverallTimeout);
            history.push(unstarted("c", "lookup"));
        } else {
            assert_eq!(result.termination, ToolRunnerTermination::TurnLimit);
        }
        assert_eq!(last_message(&result), json!(history));
        for id in ["a", "b"] {
            assert_one_final_result(&result, id);
        }
        assert_every_call_is_answered(&result, "queued");
    }
}

/// A note that a call is running is no final result.
fn assert_one_final_result(result: &ToolRunnerResult, id: &str) {
    let messages = serde_json::to_value(&result.messages).unwrap();
    let messages = messages.as_array().unwrap().iter();
    let results = messages
        .filter_map(|message| message["content"].as_array())
        .flatten()
        .filter(|block| block["tool_use_id"] == id && block["status"] != "running");
    assert_eq!(results.count(), 1, "{id}: {:?}", result.messages);
}
