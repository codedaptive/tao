// codechi:test zit
use ports::Clock;
use ports_fakes::FakeClock;
use std::io;
use std::time::Duration;

use crate::wait_deadline::wait_deadline;

#[test]
fn an_answer_on_the_third_poll_is_returned_after_three_polls() {
    let clock = FakeClock::new(0);
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Ok((polls == 3).then_some("done"))
        },
        Duration::from_secs(60),
        &clock,
    );
    assert_eq!(answer.unwrap(), Some("done"));
    assert_eq!(polls, 3);
    assert_eq!(clock.now(), Duration::from_millis(20));
}

#[test]
fn a_zero_timeout_polls_once_then_gives_none() {
    let clock = FakeClock::new(0);
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Ok(None::<u8>)
        },
        Duration::ZERO,
        &clock,
    );
    assert_eq!(answer.unwrap(), None);
    assert_eq!(polls, 1);
    assert_eq!(clock.now(), Duration::ZERO);
}

#[test]
fn a_zero_timeout_still_takes_an_answer_from_the_first_poll() {
    let clock = FakeClock::new(0);
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Ok(Some(7))
        },
        Duration::ZERO,
        &clock,
    );
    assert_eq!(answer.unwrap(), Some(7));
    assert_eq!(polls, 1);
    assert_eq!(clock.now(), Duration::ZERO);
}

#[test]
fn a_poll_error_is_returned_at_once() {
    let clock = FakeClock::new(0);
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Err::<Option<u8>, _>(io::Error::other("wait failed"))
        },
        Duration::from_secs(60),
        &clock,
    );
    assert_eq!(answer.unwrap_err().to_string(), "wait failed");
    assert_eq!(polls, 1);
    assert_eq!(clock.now(), Duration::ZERO);
}

#[test]
fn a_deadline_past_the_clock_range_keeps_polling_until_an_answer() {
    let clock = FakeClock::new(0);
    clock.sleep(Duration::from_millis(1));
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Ok((polls == 3).then_some("done"))
        },
        Duration::MAX,
        &clock,
    );
    assert_eq!(answer.unwrap(), Some("done"));
    assert_eq!(polls, 3);
    assert_eq!(clock.now(), Duration::from_millis(21));
}

#[test]
fn a_remaining_time_shorter_than_the_poll_step_is_slept_exactly() {
    let clock = FakeClock::new(0);
    let mut polls = 0;
    let answer = wait_deadline(
        || {
            polls += 1;
            Ok(None::<u8>)
        },
        Duration::from_millis(15),
        &clock,
    );
    assert_eq!(answer.unwrap(), None);
    assert_eq!(polls, 3);
    assert_eq!(clock.now(), Duration::from_millis(15));
}
