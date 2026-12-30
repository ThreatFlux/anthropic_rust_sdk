use super::*;
use threatflux_anthropic_sdk::tool_runner::ToolRunnerResult;
use tokio::sync::Notify;

/// `build` runs in the background until the gate opens; `lookup` opens it.
fn gated_registry(gate: Arc<Notify>) -> ToolRegistry {
    let done = Arc::new(Notify::new());
    let (building, built) = (gate.clone(), done.clone());
    let mut registry = build_registry(move |_| {
        let (gate, done) = (building.clone(), built.clone());
        async move {
            gate.notified().await;
            done.notify_one();
            Ok(ToolResultContent::Text("built".into()))
        }
    });
    registry
        .register_typed::<Input, _, _>(tool("lookup"), move |_| {
            let (gate, done) = (gate.clone(), done.clone());
            async move {
                gate.notify_one();
                done.notified().await;
                Ok(ToolResultContent::Text("found".into()))
            }
        })
        .unwrap();
    registry
}

fn build_registry<F, Fut>(callback: F) -> ToolRegistry
where
    F: Fn(Input) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = threatflux_anthropic_sdk::Result<ToolResultContent>>
        + Send
        + 'static,
{
    let mut registry = ToolRegistry::new();
    registry.register_typed(tool("build"), callback).unwrap();
    registry.run_in_background("build").unwrap();
    registry
}

fn two_at_once() -> ToolRunnerOptions {
    let mut options = ToolRunnerOptions::default();
    options.max_parallel_calls = 2;
    options
}

fn call(id: &str, name: &str) -> Value {
    response(
        vec![tool_call(id, name, json!({"value": 1}))],
        Some("tool_use"),
    )
}

fn wait(id: &str, input: Value) -> Value {
    response(vec![tool_call(id, "wait", input)], Some("tool_use"))
}

fn text(text: &str) -> Value {
    response(vec![json!({"type":"text","text":text})], Some("end_turn"))
}

fn tool_result(id: &str, content: &str) -> Value {
    json!({"type":"tool_result","tool_use_id":id,"content":content,"is_error":false})
}

fn running(id: &str) -> Value {
    json!({"type":"tool_result","tool_use_id":id,"status":"running",
           "content":"build is running in the background. Its result will follow."})
}

fn stopped(id: &str) -> Value {
    json!({"type":"tool_result","tool_use_id":id,"status":"failed",
           "content":"build ended without a result. Its outcome is unknown."})
}

async fn wire(server: &MockServer) -> Vec<Value> {
    let requests = server.received_requests().await.unwrap();
    requests
        .iter()
        .map(|request| serde_json::from_slice(&request.body).unwrap())
        .collect()
}

/// The blocks of the message that ends a request.
fn last(request: &Value) -> &Value {
    &request["messages"].as_array().unwrap().last().unwrap()["content"]
}

fn last_message(result: &ToolRunnerResult) -> Value {
    serde_json::to_value(&result.messages.last().unwrap().content).unwrap()
}

#[tokio::test]
async fn a_result_that_is_ready_between_turns_joins_the_next_message() {
    let server = MockServer::start().await;
    sequence(
        &server,
        vec![call("a", "build"), call("b", "lookup"), text("done")],
    )
    .await;
    let registry = gated_registry(Arc::new(Notify::new()));
    let result = runner(&server, registry, two_at_once())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.started_calls, ["a", "b"]);
    assert_eq!(result.completed_calls, ["b", "a"]);
    let sent = wire(&server).await;
    for request in &sent {
        let tools = request["tools"].as_array().unwrap();
        assert_eq!(tools[2], json!({"type":"wait_20261101","name":"wait"}));
    }
    assert_eq!(last(&sent[1]), &json!([running("a")]));
    assert_eq!(
        last(&sent[2]),
        &json!([tool_result("b", "found"), tool_result("a", "built")])
    );
    // The history that the first requests sent stays as it was.
    assert_eq!(sent[2]["messages"][2], sent[1]["messages"][2]);
}

#[tokio::test]
async fn a_wait_is_held_until_a_background_call_ends() {
    let server = MockServer::start().await;
    let responses = vec![call("a", "build"), wait("w", json!({})), text("done")];
    sequence(&server, responses).await;
    let gate = Arc::new(Notify::new());
    let opened = gate.clone();
    let registry = build_registry(move |_| {
        let gate = opened.clone();
        async move {
            gate.notified().await;
            Ok(ToolResultContent::Text("built".into()))
        }
    });
    let runner = runner(&server, registry, ToolRunnerOptions::default());
    let run = tokio::spawn(async move { runner.run(request(), None).await });
    while server.received_requests().await.unwrap().len() < 2 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(wire(&server).await.len(), 2);
    gate.notify_one();
    let result = run.await.unwrap();
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(
        last(&wire(&server).await[2]),
        &json!([
            tool_result("w", "A result arrived."),
            tool_result("a", "built")
        ])
    );
}

#[tokio::test]
async fn a_wait_ends_at_its_limit_and_is_not_held_without_a_reason() {
    let server = MockServer::start().await;
    let beside_server_call = response(
        vec![
            json!({"type":"server_tool_use","id":"s","name":"web_search","input":{}}),
            tool_call("w2", "wait", json!({})),
        ],
        Some("tool_use"),
    );
    sequence(
        &server,
        vec![
            call("a", "build"),
            wait("w1", json!({"timeout_seconds": 0})),
            beside_server_call,
            wait("w3", json!({"timeout_seconds": 60})),
            call("b", "lookup"),
            wait("w4", json!({})),
            text("done"),
        ],
    )
    .await;
    let registry = gated_registry(Arc::new(Notify::new()));
    let mut request = request();
    let mut tools = registry.definitions();
    tools.push(Tool::wait().with_config("max_wait_seconds", json!(1)));
    request.tools = Some(tools);
    let result = runner(&server, registry, two_at_once())
        .run(request, None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.started_calls, ["a", "b"]);
    let sent = wire(&server).await;
    assert_eq!(sent[0]["tools"].as_array().unwrap().len(), 3);
    let answers = [
        (2, "w1", "No news. The wait ended after 0 seconds."),
        (3, "w2", "No news. The wait ended after 0 seconds."),
        (4, "w3", "No news. The wait ended after 1 seconds."),
        (6, "w4", "No call is running."),
    ];
    for (index, id, answer) in answers {
        assert_eq!(last(&sent[index]), &json!([tool_result(id, answer)]));
    }
}

#[tokio::test]
async fn a_call_still_running_at_the_end_of_a_turn_gets_its_result_sent() {
    for empty_turn in [false, true] {
        let server = MockServer::start().await;
        let second = if empty_turn {
            response(vec![], Some("end_turn"))
        } else {
            text("The build runs.")
        };
        sequence(&server, vec![call("a", "build"), second, text("done")]).await;
        let registry = build_registry(|_| async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok(ToolResultContent::Text("built".into()))
        });
        let result = runner(&server, registry, ToolRunnerOptions::default())
            .run(request(), None)
            .await;
        assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
        assert_eq!(result.responses.len(), 3);
        let sent = wire(&server).await;
        assert_eq!(last(&sent[2]), &json!([tool_result("a", "built")]));
        // An empty turn is left out, so the result takes the place of the first one.
        let messages = sent[2]["messages"].as_array().unwrap().len();
        assert_eq!(messages, if empty_turn { 3 } else { 5 });
    }
}

#[tokio::test]
async fn a_failed_background_call_follows_the_callback_error_policy() {
    for sanitize in [false, true] {
        let server = MockServer::start().await;
        let mut responses = vec![call("a", "build"), wait("w", json!({}))];
        if sanitize {
            responses.push(text("handled"));
        }
        sequence(&server, responses).await;
        let registry = build_registry(|_| async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Err(AnthropicError::invalid_input("private callback detail"))
        });
        let mut options = ToolRunnerOptions::default();
        if sanitize {
            options.callback_errors = CallbackErrorPolicy::ReturnSanitizedError;
        }
        let result = runner(&server, registry, options)
            .run(request(), None)
            .await;
        let waited = tool_result("w", "A result arrived.");
        if sanitize {
            assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
            assert_eq!(result.completed_calls, ["a"]);
            let failed = json!({"type":"tool_result","tool_use_id":"a","is_error":true,
                                "content":"Tool execution failed"});
            assert_eq!(last(&wire(&server).await[2]), &json!([waited, failed]));
        } else {
            assert_eq!(result.termination, ToolRunnerTermination::CallbackFailed);
            assert!(result.error.is_some());
            assert!(result.completed_calls.is_empty());
            assert_eq!(last_message(&result), json!([waited, stopped("a")]));
        }
    }
}

#[tokio::test]
async fn cancellation_stops_background_calls_and_closes_them_in_the_history() {
    struct Dropped(Arc<AtomicUsize>);
    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let server = MockServer::start().await;
    sequence(&server, vec![call("a", "build"), call("b", "stop")]).await;
    let dropped = Arc::new(AtomicUsize::new(0));
    let counter = dropped.clone();
    let mut registry = build_registry(move |_| {
        let guard = Dropped(counter.clone());
        async move {
            let _guard = guard;
            futures::future::pending().await
        }
    });
    let cancellation = ToolRunnerCancellation::new();
    let token = cancellation.clone();
    registry
        .register_typed::<Input, _, _>(tool("stop"), move |_| {
            token.cancel();
            async { Ok(ToolResultContent::Text("stopped".into())) }
        })
        .unwrap();
    let result = runner(&server, registry, two_at_once())
        .with_cancellation(cancellation)
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::Cancelled);
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    assert_eq!(result.started_calls, ["a", "b"]);
    assert_eq!(result.completed_calls, ["b"]);
    assert_eq!(
        last_message(&result),
        json!([tool_result("b", "stopped"), stopped("a")])
    );
}

#[tokio::test]
async fn an_interrupted_wait_is_answered_in_the_history() {
    let server = MockServer::start().await;
    sequence(&server, vec![call("a", "build"), wait("w", json!({}))]).await;
    let registry = build_registry(|_| futures::future::pending());
    let mut options = ToolRunnerOptions::default();
    options.overall_timeout = Duration::from_secs(1);
    let result = runner(&server, registry, options)
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::OverallTimeout);
    assert_eq!(
        last_message(&result),
        json!([tool_result("w", "A result arrived."), stopped("a")])
    );
}

#[tokio::test]
async fn budgets_apply_to_background_calls() {
    for budget in ["calls", "bytes", "time"] {
        let server = MockServer::start().await;
        let second = if budget == "calls" {
            call("b", "build")
        } else {
            text("The build runs.")
        };
        sequence(&server, vec![call("a", "build"), second]).await;
        let registry = build_registry(move |_| async move {
            if budget != "bytes" {
                futures::future::pending::<()>().await;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok(ToolResultContent::Text("built".repeat(100)))
        });
        let mut options = ToolRunnerOptions::default();
        let expected = match budget {
            "calls" => {
                options.max_tool_calls = 1;
                ToolRunnerTermination::CallLimit
            }
            "bytes" => {
                options.max_result_bytes = 100;
                ToolRunnerTermination::ResultLimit
            }
            _ => {
                options.call_timeout = Duration::from_millis(200);
                ToolRunnerTermination::CallbackFailed
            }
        };
        let result = runner(&server, registry, options)
            .run(request(), None)
            .await;
        assert_eq!(result.termination, expected);
        assert_eq!(result.started_calls, ["a"]);
        assert_eq!(last_message(&result), json!([stopped("a")]));
    }
}

#[tokio::test]
async fn background_calls_share_the_parallel_limit() {
    let server = MockServer::start().await;
    let calls = ["a", "b", "c"].map(|id| tool_call(id, "build", json!({"value": 1})));
    let responses = vec![
        response(calls.into(), Some("tool_use")),
        text("1"),
        text("2"),
        text("3"),
        text("done"),
    ];
    sequence(&server, responses).await;
    let active = Arc::new(AtomicUsize::new(0));
    let registry = build_registry(move |_| {
        let active = active.clone();
        async move {
            assert_eq!(active.fetch_add(1, Ordering::SeqCst), 0);
            tokio::time::sleep(Duration::from_millis(100)).await;
            active.fetch_sub(1, Ordering::SeqCst);
            Ok(ToolResultContent::Text("built".into()))
        }
    });
    let result = runner(&server, registry, ToolRunnerOptions::default())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.completed_calls, ["a", "b", "c"]);
    assert_eq!(
        last(&wire(&server).await[1]),
        &json!([running("a"), running("b"), running("c")])
    );
}

/// Runs `responses` with a limit of `max` bytes and checks that every result
/// that was sent keeps to it.
async fn run_within(max: usize, responses: Vec<Value>) -> ToolRunnerResult {
    let server = MockServer::start().await;
    sequence(&server, responses).await;
    let registry = build_registry(|_| async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        Ok(ToolResultContent::Text("built".into()))
    });
    let mut options = ToolRunnerOptions::default();
    options.max_result_bytes = max;
    let result = runner(&server, registry, options)
        .run(request(), None)
        .await;
    for request in wire(&server).await {
        let messages = request["messages"].as_array().unwrap();
        for block in messages
            .iter()
            .filter_map(|m| m["content"].as_array())
            .flatten()
        {
            if block["type"] == "tool_result" {
                let size = block["content"].to_string().len();
                assert!(size <= max, "{size} bytes sent: {block}");
            }
        }
    }
    result
}

#[tokio::test]
async fn the_result_limit_covers_the_notes_of_the_runner() {
    let note = running("a")["content"].to_string().len();
    for max in [8, note - 1] {
        let result = run_within(max, vec![call("a", "build")]).await;
        assert_eq!(result.termination, ToolRunnerTermination::ResultLimit);
        assert!(result.error.is_some());
        // The callback has not run, so nothing happened that the model misses.
        assert!(result.started_calls.is_empty());
    }
    let turns = vec![call("a", "build"), wait("w", json!({})), text("done")];
    let result = run_within(note, turns).await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.completed_calls, ["a"]);

    let answer = "No call is running.";
    let result = run_within(answer.len() + 1, vec![wait("w", json!({}))]).await;
    assert_eq!(result.termination, ToolRunnerTermination::ResultLimit);
    // The history is still complete.
    assert_eq!(last_message(&result), json!([tool_result("w", answer)]));
    let turns = vec![wait("w", json!({})), text("done")];
    let result = run_within(answer.len() + 2, turns).await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
}

/// Runs one turn with these calls and returns how many callbacks ran at once.
async fn peak(calls: &[(&str, &str)], limit: usize, disable: Option<bool>) -> usize {
    let server = MockServer::start().await;
    let blocks = calls
        .iter()
        .map(|(id, name)| tool_call(id, name, json!({"value": 1})))
        .collect();
    let first = ResponseTemplate::new(200).set_body_json(response(blocks, Some("tool_use")));
    let later = ResponseTemplate::new(200).set_body_json(text("done"));
    Mock::given(method("POST"))
        .respond_with(first)
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(later)
        .mount(&server)
        .await;

    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let highest = peak.clone();
    let callback = move |_: Input| {
        let (active, highest) = (active.clone(), highest.clone());
        async move {
            let now = active.fetch_add(1, Ordering::SeqCst) + 1;
            highest.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(100)).await;
            active.fetch_sub(1, Ordering::SeqCst);
            Ok(ToolResultContent::Text("built".into()))
        }
    };
    let mut registry = build_registry(callback.clone());
    registry
        .register_typed::<Input, _, _>(tool("lookup"), callback)
        .unwrap();
    let mut options = ToolRunnerOptions::default();
    options.max_parallel_calls = limit;
    let mut request = request();
    request.tool_choice = disable.map(|disable| {
        ToolChoice::Auto
            .with_disable_parallel_tool_use(disable)
            .unwrap()
    });
    let result = runner(&server, registry, options).run(request, None).await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(result.completed_calls.len(), calls.len());
    peak.load(Ordering::SeqCst)
}

#[tokio::test]
async fn disabling_parallel_tool_use_covers_background_calls() {
    let background = [("a", "build"), ("b", "build"), ("c", "build")];
    let mixed = [("a", "build"), ("b", "lookup")];
    for calls in [&background[..], &mixed[..]] {
        assert_eq!(peak(calls, 1, None).await, 1);
        assert_eq!(peak(calls, 2, None).await, 2);
        assert_eq!(peak(calls, 2, Some(false)).await, 2);
        assert_eq!(peak(calls, 2, Some(true)).await, 1);
    }
}

#[tokio::test]
async fn a_call_made_by_code_is_answered_once_with_its_result() {
    let server = MockServer::start().await;
    let mut by_code = tool_call("a", "build", json!({"value": 1}));
    by_code["caller"] = json!({"type":"code_execution_20260120","tool_id":"srvtoolu_1"});
    let responses = vec![response(vec![by_code], Some("tool_use")), text("done")];
    sequence(&server, responses).await;
    let registry = build_registry(|_| async { Ok(ToolResultContent::Text("built".into())) });
    let result = runner(&server, registry, ToolRunnerOptions::default())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(
        last(&wire(&server).await[1]),
        &json!([tool_result("a", "built")])
    );
}

#[tokio::test]
async fn without_a_background_tool_nothing_changes() {
    let server = MockServer::start().await;
    sequence(&server, vec![call("a", "calculate"), text("done")]).await;
    let registry = counting_registry(Arc::new(AtomicUsize::new(0)));
    let result = runner(&server, registry, ToolRunnerOptions::default())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    let sent = wire(&server).await;
    assert_eq!(sent[0]["tools"].as_array().unwrap().len(), 1);
    assert_eq!(last(&sent[1]), &json!([tool_result("a", "2")]));

    // The runner answers `wait` only for a registry that has a background tool.
    let server = MockServer::start().await;
    sequence(&server, vec![wait("w", json!({}))]).await;
    let mut request = request();
    request.tools = Some(vec![Tool::wait()]);
    let result = runner(&server, ToolRegistry::new(), ToolRunnerOptions::default())
        .run(request, None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::InvalidToolCall);
}

#[tokio::test]
async fn background_registration_is_validated() {
    let mut registry = ToolRegistry::new();
    assert!(registry.run_in_background("missing").is_err());
    for name in ["build", "wait"] {
        registry
            .register_typed::<Input, _, _>(tool(name), |_| futures::future::pending())
            .unwrap();
    }
    registry.run_in_background("build").unwrap();
    // A custom tool cannot share its name with the wait tool.
    let server = MockServer::start().await;
    let result = runner(&server, registry, ToolRunnerOptions::default())
        .run(request(), None)
        .await;
    assert_eq!(result.termination, ToolRunnerTermination::InvalidRequest);
    assert!(server.received_requests().await.unwrap().is_empty());
}
