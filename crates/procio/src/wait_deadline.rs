use std::io;
use ports::Clock;
use std::time::Duration;

const POLL_STEP: Duration = Duration::from_millis(10);

pub(crate) fn wait_deadline<T, C: Clock>(
    mut poll: impl FnMut() -> io::Result<Option<T>>,
    timeout: Duration,
    clock: &C,
) -> io::Result<Option<T>> {
    let deadline = clock.now().checked_add(timeout);
    loop {
        if let Some(answer) = poll()? {
            return Ok(Some(answer));
        }
        let remaining = match deadline {
            Some(deadline) => deadline.saturating_sub(clock.now()),
            None => POLL_STEP,
        };
        if remaining.is_zero() {
            return Ok(None);
        }
        clock.sleep(remaining.min(POLL_STEP));
    }
}
