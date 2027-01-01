//! A panic reaches the caller only after every other callback of the run is gone.

use super::{background::*, *};
use std::sync::atomic::AtomicBool;

/// Takes its time to clean up and then says so.
struct SlowCleanup(Arc<AtomicBool>);
impl Drop for SlowCleanup {
    fn drop(&mut self) {
        std::thread::sleep(Duration::from_millis(300));
        self.0.store(true, Ordering::SeqCst);
    }
}

struct PanicsOnDrop;
impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        panic!("expected");
    }
}

/// What panics while a build is running in the background.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Panics {
    /// Another build, while the run waits for a result.
    Build,
    /// Another build, while the run waits for a response until its time is up.
    BuildDuringRequest,
    /// A lookup in the foreground.
    Lookup,
    /// The execution hook, for a later call.
    Hook,
    /// What the hook holds when the time is up.
    DroppedHook,
}

fn turns(panics: Panics) -> Vec<ResponseTemplate> {
    let ok = |body: Value| ResponseTemplate::new(200).set_body_json(body);
    let running = tool_call("running", "build", json!({"value": 2}));
    let first = match panics {
        Panics::Build | Panics::BuildDuringRequest => {
            vec![running, tool_call("a", "build", json!({"value": 1}))]
        }
        Panics::Lookup => vec![running, tool_call("a", "lookup", json!({"value": 1}))],
        Panics::Hook | Panics::DroppedHook => vec![running],
    };
    let second = match panics {
        Panics::BuildDuringRequest => ok(text("late")).set_delay(Duration::from_secs(60)),
        Panics::Hook | Panics::DroppedHook => ok(call("a", "lookup")),
        _ => ok(wait("w", json!({}))),
    };
    vec![ok(response(first, Some("tool_use"))), second]
}

fn registry(started: Arc<AtomicUsize>, cleaned_up: Arc<AtomicBool>) -> ToolRegistry {
    let callback = move |input: Input| {
        let (started, cleaned_up) = (started.clone(), cleaned_up.clone());
        async move {
            if input.value == 1 {
                reached(&started, 1).await;
                panic!("expected");
            }
            let _held = SlowCleanup(cleaned_up);
            started.fetch_add(1, Ordering::SeqCst);
            futures::future::pending().await
        }
    };
    let mut registry = build_registry(callback.clone());
    registry
        .register_typed::<Input, _, _>(tool("lookup"), callback)
        .unwrap();
    registry
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_panic_reaches_the_caller_after_the_other_callbacks_are_gone() {
    for panics in [
        Panics::Build,
        Panics::BuildDuringRequest,
        Panics::Lookup,
        Panics::Hook,
        Panics::DroppedHook,
    ] {
        let server = MockServer::start().await;
        let (turns, turn) = (turns(panics), AtomicUsize::new(0));
        Mock::given(method("POST"))
            .respond_with(move |_: &Request| turns[turn.fetch_add(1, Ordering::SeqCst)].clone())
            .mount(&server)
            .await;
        let started = Arc::new(AtomicUsize::new(0));
        let cleaned_up = Arc::new(AtomicBool::new(false));
        let registry = registry(started.clone(), cleaned_up.clone());
        let mut options = ToolRunnerOptions::default();
        options.max_parallel_calls = 2;
        if matches!(panics, Panics::BuildDuringRequest | Panics::DroppedHook) {
            options.overall_timeout = LATE_DEADLINE;
        }
        let runner = runner(&server, registry, options).with_execution_hook(move |call| {
            let started = started.clone();
            async move {
                if call.name == "lookup" && panics != Panics::Lookup {
                    let held = PanicsOnDrop;
                    reached(&started, 1).await;
                    if panics == Panics::DroppedHook {
                        futures::future::pending::<()>().await;
                    }
                    drop(held);
                }
                Ok(())
            }
        });
        let run = tokio::spawn(async move { runner.run(request(), None).await });
        let panic = run.await.expect_err("the panic").into_panic();
        // Read at once: the caller may already start its recovery.
        assert!(cleaned_up.load(Ordering::SeqCst), "{panics:?}");
        assert_eq!(panic.downcast_ref(), Some(&"expected"), "{panics:?}");
    }
}
