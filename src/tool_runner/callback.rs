use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A callback at work. Its panics go to the gate, which passes the first one on
/// to the caller once nothing else runs.
///
/// That includes a panic while it is dropped. If it left the drop, it would end
/// the process whenever another callback of the run had panicked already.
pub(super) struct Callback {
    /// Until it is dropped.
    work: Option<BoxFuture<'static, Result<ToolResultContent>>>,
    gate: Gate,
}
impl Callback {
    pub(super) fn new(work: BoxFuture<'static, Result<ToolResultContent>>, gate: Gate) -> Self {
        Self {
            work: Some(work),
            gate,
        }
    }

    /// The outcome, or nothing if the callback panicked.
    pub(super) async fn run(&mut self) -> Option<Result<ToolResultContent>> {
        let work = self.work.as_mut()?;
        AssertUnwindSafe(work)
            .catch_unwind()
            .await
            .map_err(|panic| self.gate.close_after_panic(panic))
            .ok()
    }

    /// Drop the callback with all that it holds. Returns whether that went well.
    pub(super) fn release(&mut self) -> bool {
        let work = self.work.take();
        catch_unwind(AssertUnwindSafe(|| drop(work)))
            .map_err(|panic| self.gate.close_after_panic(panic))
            .is_ok()
    }
}
impl Drop for Callback {
    fn drop(&mut self) {
        self.release();
    }
}
