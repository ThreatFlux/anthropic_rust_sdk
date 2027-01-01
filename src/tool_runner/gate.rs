use super::*;
use std::{
    any::Any,
    sync::{MutexGuard, PoisonError},
};
use tokio::{sync::Semaphore, time::Instant};

enum Cause {
    Failure(RunFailure),
    Panic(Box<dyn Any + Send>),
}

#[derive(Default)]
struct Stop {
    stopped: bool,
    /// Why. The run takes a failure when it notices it, but a panic stays here
    /// until everything else has ended.
    cause: Option<Cause>,
    /// The ledger of started calls.
    started: Vec<String>,
}
impl Stop {
    /// The first failure is the one that the run reports.
    fn close(&mut self, failure: RunFailure) {
        if !self.stopped {
            self.stopped = true;
            self.cause = Some(Cause::Failure(failure));
        }
    }
}

/// What every callback of a run passes before it starts.
///
/// Whatever ends the run closes the gate before the slots of the callbacks are
/// free again, so no callback that waits for a slot can start after the end.
#[derive(Clone)]
pub(super) struct Gate {
    pub(super) slots: Arc<Semaphore>,
    stop: Arc<Mutex<Stop>>,
    deadline: Instant,
    cancellation: ToolRunnerCancellation,
}
impl Gate {
    pub(super) fn new(
        parallel: usize,
        deadline: Instant,
        cancellation: ToolRunnerCancellation,
    ) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(parallel)),
            stop: Arc::default(),
            deadline,
            cancellation,
        }
    }

    /// Enter a call into the ledger of started calls, unless the run has ended,
    /// was cancelled or is out of time.
    pub(super) fn admit(&self, id: &str) -> bool {
        // Everything is checked under the lock, since waiting for it takes time. A
        // call so either started before the gate closed or not at all.
        let mut stop = self.lock();
        self.close_if_over(&mut stop);
        if !stop.stopped {
            stop.started.push(id.to_owned());
        }
        !stop.stopped
    }

    /// A long poll can use up the time before the run itself notices.
    fn close_if_over(&self, stop: &mut Stop) {
        if self.cancellation.is_cancelled() {
            stop.close((ToolRunnerTermination::Cancelled, None));
        } else if Instant::now() >= self.deadline {
            stop.close((ToolRunnerTermination::OverallTimeout, None));
        }
    }

    /// The calls that started so far.
    pub(super) fn started_calls(&self) -> Vec<String> {
        self.lock().started.clone()
    }

    /// Let no more callbacks start. The caller knows why.
    pub(super) fn shut(&self) {
        self.lock().stopped = true;
    }

    /// Some of the callers run in a drop, so this must not panic.
    fn lock(&self) -> MutexGuard<'_, Stop> {
        self.stop.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Pass on the panic that ended the run, if there was one. This is for the very
    /// end, when no callback runs any more.
    pub(super) fn resume_panic(&self) {
        if std::thread::panicking() {
            return;
        }
        let cause = self.lock().cause.take();
        if let Some(Cause::Panic(panic)) = cause {
            std::panic::resume_unwind(panic);
        }
    }

    /// Shut the gate when the returned guard is dropped before `disarm`.
    pub(super) fn shut_on_drop(&self) -> ShutOnDrop {
        ShutOnDrop(Some(self.clone()))
    }

    /// Close the gate, unless something else closed it before.
    pub(super) fn close(&self, failure: RunFailure) {
        self.lock().close(failure);
    }

    /// Close the gate. A panic always reaches the caller, so it takes the place
    /// of a failure, even of one that the run has taken already.
    pub(super) fn close_after_panic(&self, panic: Box<dyn Any + Send>) {
        let mut stop = self.lock();
        stop.stopped = true;
        if !matches!(stop.cause, Some(Cause::Panic(_))) {
            stop.cause = Some(Cause::Panic(panic));
        }
    }

    /// How the run ended. A callback may have ended it while the run was busy
    /// with something else, like a request that then failed or ran out of time.
    /// Only a cancellation keeps its termination, since the caller asked for it.
    pub(super) fn settle(
        &self,
        result: &mut ToolRunnerResult,
        termination: ToolRunnerTermination,
    ) -> ToolRunnerTermination {
        self.shut();
        match self.check() {
            Ok(()) => termination,
            Err((_, error)) if termination == ToolRunnerTermination::Cancelled => {
                result.error = error;
                termination
            }
            Err(failure) => result.stop(failure),
        }
    }

    /// Fail if the run may not start anything more: the gate is closed, the run was
    /// cancelled or it is out of time.
    pub(super) fn check_open(&self) -> RunResult<()> {
        self.close_if_over(&mut self.lock());
        self.check()
    }

    /// Fail with the cause if the gate is closed. After a panic, the failure only
    /// ends the run. `resume_panic` then takes the panic to the caller.
    pub(super) fn check(&self) -> RunResult<()> {
        let mut stop = self.lock();
        match stop.cause.take() {
            None => Ok(()),
            Some(Cause::Failure(failure)) => Err(failure),
            panic => {
                stop.cause = panic;
                Err((ToolRunnerTermination::CallbackFailed, None))
            }
        }
    }
}

/// Shuts the gate if the future that holds it is dropped.
pub(super) struct ShutOnDrop(Option<Gate>);
impl ShutOnDrop {
    pub(super) fn disarm(mut self) {
        self.0 = None;
    }
}
impl Drop for ShutOnDrop {
    fn drop(&mut self) {
        if let Some(gate) = &self.0 {
            gate.shut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    /// A call that has to wait for the lock starts only if the run still goes on
    /// once it has it.
    #[test]
    fn a_run_that_ends_while_a_call_waits_for_the_lock_keeps_it_from_starting() {
        let soon = Duration::from_millis(200);
        for (cancel, deadline, end) in [
            (false, soon, Some(ToolRunnerTermination::OverallTimeout)),
            (true, soon * 100, Some(ToolRunnerTermination::Cancelled)),
            (false, soon * 100, None),
        ] {
            let cancellation = ToolRunnerCancellation::new();
            let gate = Gate::new(1, Instant::now() + deadline, cancellation.clone());
            let admitted = thread::scope(|scope| {
                let held = gate.stop.lock().unwrap();
                let call = scope.spawn(|| gate.admit("a"));
                thread::sleep(soon / 2);
                assert!(!call.is_finished());
                if cancel {
                    cancellation.cancel();
                }
                thread::sleep(soon);
                drop(held);
                call.join().unwrap()
            });
            assert_eq!(admitted, end.is_none());
            assert_eq!(gate.started_calls().is_empty(), end.is_some());
            let cause = gate.check().err().map(|(termination, _)| termination);
            assert_eq!(cause, end);
        }
    }
}
