use super::*;
use std::{any::Any, sync::PoisonError};
use tokio::{sync::Semaphore, time::Instant};

enum Cause {
    Failure(RunFailure),
    Panic(Box<dyn Any + Send>),
}

#[derive(Default)]
struct Stop {
    stopped: bool,
    /// Why, until the run has taken it.
    cause: Option<Cause>,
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
}
impl Gate {
    pub(super) fn new(parallel: usize, deadline: Instant) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(parallel)),
            stop: Arc::default(),
            deadline,
        }
    }

    /// Enter a call into the ledger of started calls, unless the run has ended or
    /// is out of time.
    pub(super) fn admit(&self, id: &str, started: &StartedCalls) -> bool {
        if Instant::now() >= self.deadline {
            self.close((ToolRunnerTermination::OverallTimeout, None));
        }
        // Locked until the call is in the ledger, so that it either started before
        // the gate closed or not at all.
        let stop = self.stop.lock().expect("gate poisoned");
        if !stop.stopped {
            let mut started = started.lock().expect("tool-start ledger poisoned");
            started.push(id.to_owned());
        }
        !stop.stopped
    }

    /// Let no more callbacks start. The caller knows why.
    pub(super) fn shut(&self) {
        // Runs in a drop, so it must not panic.
        let mut stop = self.stop.lock().unwrap_or_else(PoisonError::into_inner);
        stop.stopped = true;
    }

    /// Shut the gate when the returned guard is dropped before `disarm`.
    pub(super) fn shut_on_drop(&self) -> ShutOnDrop {
        ShutOnDrop(Some(self.clone()))
    }

    /// Close the gate. The first failure is the one that the run reports.
    pub(super) fn close(&self, failure: RunFailure) {
        let mut stop = self.stop.lock().expect("gate poisoned");
        if !stop.stopped {
            stop.stopped = true;
            stop.cause = Some(Cause::Failure(failure));
        }
    }

    /// Close the gate. A panic always reaches the caller, so it takes the place
    /// of a failure, even of one that the run has taken already.
    pub(super) fn close_after_panic(&self, panic: Box<dyn Any + Send>) {
        let mut stop = self.stop.lock().expect("gate poisoned");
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

    /// Fail with the cause if the gate is closed. A panic in a callback reaches
    /// the caller here.
    pub(super) fn check(&self) -> RunResult<()> {
        let cause = self.stop.lock().expect("gate poisoned").cause.take();
        match cause {
            None => Ok(()),
            Some(Cause::Failure(failure)) => Err(failure),
            Some(Cause::Panic(panic)) => std::panic::resume_unwind(panic),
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
