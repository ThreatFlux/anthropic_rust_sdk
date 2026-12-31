//! Callbacks that panic outside their own work: when what they hold is dropped.

use super::{background::*, *};

struct PanicsOnDrop;
impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        panic!("the cleanup panicked");
    }
}

/// What stops the pending callback, and so drops what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    TurnLimit,
    OverallTimeout,
    Cancelled,
    CallTimeout,
}

/// One build never ends. A second one waits for its slot. Returns the panic that
/// reached the caller and how many builds started.
async fn run_until(end: End, background: bool) -> (Option<String>, usize) {
    let server = MockServer::start().await;
    let name = if background { "build" } else { "lookup" };
    let calls = ["a", "b"].map(|id| tool_call(id, name, json!({"value": 1})));
    let mut responses = vec![response(calls.into(), Some("tool_use"))];
    if background && end != End::TurnLimit {
        responses.push(wait("w", json!({})));
    }
    sequence(&server, responses).await;

    let starts = Arc::new(AtomicUsize::new(0));
    let started = starts.clone();
    let callback = move |_: Input| {
        started.fetch_add(1, Ordering::SeqCst);
        async {
            let _held = PanicsOnDrop;
            futures::future::pending().await
        }
    };
    let mut registry = build_registry(callback.clone());
    registry
        .register_typed::<Input, _, _>(tool("lookup"), callback)
        .unwrap();

    let mut options = ToolRunnerOptions::default();
    let limit = Duration::from_millis(500);
    let cancellation = ToolRunnerCancellation::new();
    match end {
        End::TurnLimit => options.max_turns = 1,
        End::OverallTimeout => options.overall_timeout = limit,
        End::CallTimeout => options.call_timeout = limit,
        End::Cancelled => {
            let token = cancellation.clone();
            tokio::spawn(async move {
                tokio::time::sleep(limit).await;
                token.cancel();
            });
        }
    }
    let runner = runner(&server, registry, options).with_cancellation(cancellation);
    let run = tokio::spawn(async move { runner.run(request(), None).await }).await;
    let panic = run.err().map(|error| {
        let panic = error.into_panic();
        panic.downcast_ref::<&str>().unwrap().to_string()
    });
    (panic, starts.load(Ordering::SeqCst))
}

#[tokio::test]
async fn a_panic_while_a_stopped_callback_is_dropped_reaches_the_caller() {
    for (end, background) in [
        (End::TurnLimit, true),
        (End::OverallTimeout, true),
        (End::Cancelled, true),
        (End::CallTimeout, true),
        (End::OverallTimeout, false),
        (End::Cancelled, false),
        (End::CallTimeout, false),
    ] {
        let (panic, starts) = run_until(end, background).await;
        let case = format!("{end:?}, background: {background}");
        assert_eq!(panic.as_deref(), Some("the cleanup panicked"), "{case}");
        assert_eq!(starts, 1, "{case}");
    }
}
