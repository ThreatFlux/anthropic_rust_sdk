use super::{background::*, *};
use threatflux_anthropic_sdk::tool_runner::ToolRunnerResult;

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
        let mut history = vec![stopped("a")];
        if budget == "calls" {
            history.push(unstarted("b", "build"));
        }
        assert_eq!(last_message(&result), json!(history));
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
