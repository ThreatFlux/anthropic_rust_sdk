//! Polling with one deadline for everything.

use crate::error::Result;
use std::{future::Future, time::Duration};
use tokio::time::{sleep_until, timeout_at, Instant};

/// Longer than any wait that makes sense, for a `max_wait` that no clock can hold.
const FAR_FUTURE: Duration = Duration::from_secs(60 * 60 * 24 * 365 * 30);

/// Repeat `read` until `done` accepts what it returned. Returns nothing if
/// `max_wait` ends first, even in the middle of a read or a pause. No read starts
/// without time left, so there is none at all for a `max_wait` of zero.
pub(crate) async fn poll_until<T, F>(
    interval: Duration,
    max_wait: Duration,
    mut read: impl FnMut() -> F,
    done: impl Fn(&T) -> bool,
) -> Result<Option<T>>
where
    F: Future<Output = Result<T>>,
{
    let start = Instant::now();
    let deadline = start.checked_add(max_wait).unwrap_or(start + FAR_FUTURE);
    while Instant::now() < deadline {
        let value = match timeout_at(deadline, read()).await {
            // A read that never yields can end late without being interrupted.
            Ok(value) if Instant::now() < deadline => value?,
            _ => break,
        };
        if done(&value) {
            return Ok(Some(value));
        }
        let next = Instant::now().checked_add(interval);
        sleep_until(next.map_or(deadline, |next| next.min(deadline))).await;
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_read_that_blocks_past_the_deadline_does_not_count() {
        let max_wait = Duration::from_millis(200);
        for (blocks_for, expected) in [(max_wait * 2, None), (Duration::ZERO, Some(1))] {
            let read = || async move {
                std::thread::sleep(blocks_for);
                Ok(1)
            };
            let result = poll_until(Duration::ZERO, max_wait, read, |_| true).await;
            assert_eq!(result.unwrap(), expected);
        }
    }
}
