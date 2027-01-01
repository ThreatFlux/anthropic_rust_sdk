//! What still starts when the run ends while calls wait for a slot.

use super::{background::*, *};
use std::{sync::atomic::AtomicBool, thread};
use threatflux_anthropic_sdk::tool_runner::ToolRunnerResult;

#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// The overall timeout.
    Deadline,
    /// The token of the caller.
    Cancelled,
    /// The caller drops the run.
    Dropped,
}

#[derive(Default)]
struct Counters {
    lookups: AtomicUsize,
    builds: AtomicUsize,
    /// The worker is kept busy until every slot is taken.
    worker_busy: AtomicBool,
}

/// Work that takes its time to stop, which leaves other threads the time to act
/// on a slot that is free already.
struct SlowToStop;
impl Drop for SlowToStop {
    fn drop(&mut self) {
        thread::sleep(Duration::from_millis(100));
    }
}

fn wait_until(ready: impl Fn() -> bool) {
    for _ in 0..5_000 {
        if ready() {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("waited too long");
}

/// `lookup` runs in the foreground and never ends. `build` runs in the background.
fn endless_registry(counters: &Arc<Counters>) -> ToolRegistry {
    let (looking, building) = (counters.clone(), counters.clone());
    let mut registry = build_registry(move |_| {
        building.builds.fetch_add(1, Ordering::SeqCst);
        async { Ok(ToolResultContent::Text("built".into())) }
    });
    registry
        .register_typed::<Input, _, _>(tool("lookup"), move |_| {
            looking.lookups.fetch_add(1, Ordering::SeqCst);
            async {
                let _work = SlowToStop;
                futures::future::pending().await
            }
        })
        .unwrap();
    registry
}

/// `slots` lookups take every slot while one build waits for them. Then the run
/// ends. Returns its result, unless it was dropped, and the number of builds.
fn run_until(end: End, slots: usize) -> (Option<ToolRunnerResult>, usize) {
    let counters = Arc::new(Counters::default());
    // The run has the thread of `block_on`. The background tasks have the worker.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let result = runtime.block_on(async {
        let server = MockServer::start().await;
        let mut calls = vec![tool_call("b", "build", json!({"value": 1}))];
        calls.extend((0..slots).map(|n| tool_call(&n.to_string(), "lookup", json!({"value": 1}))));
        sequence(&server, vec![response(calls, Some("tool_use"))]).await;

        let mut options = ToolRunnerOptions::default();
        options.max_parallel_calls = slots;
        if end == End::Deadline {
            options.overall_timeout = LATE_DEADLINE;
        }
        let cancellation = ToolRunnerCancellation::new();
        if end == End::Cancelled {
            let (token, counters) = (cancellation.clone(), counters.clone());
            tokio::spawn(async move {
                reached(&counters.lookups, slots).await;
                token.cancel();
            });
        }
        let runner = runner(&server, endless_registry(&counters), options)
            .with_cancellation(cancellation)
            .with_execution_hook(keep_worker_busy(&counters, slots));
        let run = runner.run(request(), None);
        match end {
            End::Dropped => tokio::select! {
                result = run => Some(result),
                () = reached(&counters.lookups, slots) => None,
            },
            _ => Some(run.await),
        }
    });
    // A build that started too late has the time to count itself.
    thread::sleep(Duration::from_millis(50));
    assert_eq!(counters.lookups.load(Ordering::SeqCst), slots, "{end:?}");
    (result, counters.builds.load(Ordering::SeqCst))
}

/// Without this the build could take a slot before the lookups do.
fn keep_worker_busy(
    counters: &Arc<Counters>,
    slots: usize,
) -> impl Fn(ToolCall) -> futures::future::Ready<threatflux_anthropic_sdk::Result<()>> {
    let counters = counters.clone();
    move |call| {
        if call.name == "build" {
            let busy = counters.clone();
            tokio::spawn(async move {
                busy.worker_busy.store(true, Ordering::SeqCst);
                wait_until(|| busy.lookups.load(Ordering::SeqCst) == slots);
            });
            wait_until(|| counters.worker_busy.load(Ordering::SeqCst));
        }
        futures::future::ready(Ok(()))
    }
}

#[test]
fn no_queued_call_starts_once_the_run_has_ended() {
    let cases = [End::Deadline, End::Cancelled, End::Dropped];
    thread::scope(|scope| {
        for end in cases {
            for slots in [1, 2] {
                scope.spawn(move || check_end(end, slots));
            }
        }
    });
}

fn check_end(end: End, slots: usize) {
    let (result, builds) = run_until(end, slots);
    assert_eq!(builds, 0, "{end:?}, {slots} slots");
    let Some(result) = result else {
        assert_eq!(end, End::Dropped);
        return;
    };
    let termination = match end {
        End::Deadline => ToolRunnerTermination::OverallTimeout,
        _ => ToolRunnerTermination::Cancelled,
    };
    assert_eq!(result.termination, termination);
    assert!(result.error.is_none());
    assert!(!result.started_calls.contains(&"b".to_owned()));
    assert_eq!(result.started_calls.len(), slots);
    assert_eq!(last_message(&result), json!([unstarted("b", "build")]));
}
