use super::*;
use std::any::Any;
use tokio::sync::Semaphore;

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
/// A callback that ends the run closes the gate while it still holds its slot,
/// so no callback that waits for the slot can start after it.
#[derive(Clone)]
pub(super) struct Gate {
    pub(super) slots: Arc<Semaphore>,
    stop: Arc<Mutex<Stop>>,
}
impl Gate {
    pub(super) fn new(parallel: usize) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(parallel)),
            stop: Arc::default(),
        }
    }

    pub(super) fn is_closed(&self) -> bool {
        self.stop.lock().expect("gate poisoned").stopped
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
