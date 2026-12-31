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
    let cancellation = ToolRunnerCancellation::new();
    match end {
        End::TurnLimit => options.max_turns = 1,
        End::OverallTimeout => options.overall_timeout = LATE_DEADLINE,
        End::CallTimeout => options.call_timeout = Duration::from_millis(500),
        End::Cancelled => {
            let (token, starts) = (cancellation.clone(), starts.clone());
            tokio::spawn(async move {
                reached(&starts, 1).await;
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

/// What the first of two foreground callbacks does while the second is pending.
/// Both hold something that panics when it is dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
enum First {
    Panics,
    Fails,
    StaysPending,
    /// As above, but the caller drops the run instead of waiting for its timeout.
    IsDropped,
}

/// The two callbacks wait for each other before the first one acts.
fn pair_registry(first: First, starts: Arc<AtomicUsize>) -> ToolRegistry {
    let both = Arc::new(tokio::sync::Barrier::new(2));
    let mut registry = ToolRegistry::new();
    registry
        .register_typed::<Input, _, _>(tool("work"), move |input| {
            starts.fetch_add(1, Ordering::SeqCst);
            let both = both.clone();
            async move {
                if input.value == 1 && first == First::Panics {
                    both.wait().await;
                    panic!("the work panicked");
                }
                let held = PanicsOnDrop;
                both.wait().await;
                if input.value == 1 && first == First::Fails {
                    // Only the second callback panics.
                    std::mem::forget(held);
                    return Err(AnthropicError::invalid_input("private callback detail"));
                }
                futures::future::pending().await
            }
        })
        .unwrap();
    registry
}

/// Without care a second panic ends the whole process, and this test with it.
#[tokio::test]
async fn a_second_callback_that_panics_when_dropped_does_not_end_the_process() {
    for first in [
        First::Panics,
        First::Fails,
        First::StaysPending,
        First::IsDropped,
    ] {
        let server = MockServer::start().await;
        let calls = [1, 2].map(|n| tool_call(&n.to_string(), "work", json!({"value": n})));
        sequence(&server, vec![response(calls.into(), Some("tool_use"))]).await;
        let starts = Arc::new(AtomicUsize::new(0));
        let mut options = ToolRunnerOptions::default();
        options.max_parallel_calls = 2;
        options.overall_timeout = LATE_DEADLINE;
        if first == First::IsDropped {
            options.overall_timeout = Duration::from_secs(60);
        }
        let runner = runner(&server, pair_registry(first, starts.clone()), options);
        let run = tokio::spawn(async move {
            let run = runner.run(request(), None);
            match first {
                First::IsDropped => tokio::select! {
                    _ = run => true,
                    () = reached(&starts, 2) => false,
                },
                _ => run.await.error.is_none(),
            }
        });
        let panic = run.await.expect_err("the panic").into_panic();
        let expected = match first {
            First::Panics => "the work panicked",
            _ => "the cleanup panicked",
        };
        assert_eq!(panic.downcast_ref(), Some(&expected), "{first:?}");
    }
}
