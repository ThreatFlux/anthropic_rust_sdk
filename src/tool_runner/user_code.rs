use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A future that runs code of the caller: a callback, the execution hook, or the
/// loop that starts them all.
///
/// Its panics go to the gate. The run passes the first one on to its caller once
/// nothing else runs. That includes a panic while the future is dropped. If it
/// left the drop, it would end the process whenever something else of the run had
/// panicked already.
pub(super) struct UserCode<'a, T> {
    /// Until it is dropped.
    work: Option<BoxFuture<'a, T>>,
    gate: Gate,
}
impl<'a, T> UserCode<'a, T> {
    pub(super) fn new(work: BoxFuture<'a, T>, gate: Gate) -> Self {
        Self {
            work: Some(work),
            gate,
        }
    }

    /// The outcome, or nothing if the work panicked.
    pub(super) async fn run(&mut self) -> Option<T> {
        let work = self.work.as_mut()?;
        AssertUnwindSafe(work)
            .catch_unwind()
            .await
            .map_err(|panic| self.gate.close_after_panic(panic))
            .ok()
    }

    /// Drop the future with all that it holds. Returns whether that went well.
    pub(super) fn release(&mut self) -> bool {
        let work = self.work.take();
        catch_unwind(AssertUnwindSafe(|| drop(work)))
            .map_err(|panic| self.gate.close_after_panic(panic))
            .is_ok()
    }
}
impl<T> Drop for UserCode<'_, T> {
    fn drop(&mut self) {
        self.release();
    }
}
