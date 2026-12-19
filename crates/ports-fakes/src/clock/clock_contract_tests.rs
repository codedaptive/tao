// codechi:test zut
use super::{clock_contract, FakeClock};
use ports::Clock;
use std::time::Duration;

#[test]
fn fake_clock_obeys_contract() {
    clock_contract(|| FakeClock::new(1_700_000_000));
}

#[test]
fn fake_clock_sleep_advances_elapsed_and_wall_time() {
    let clock = FakeClock::new(1_700_000_000);
    assert_eq!(clock.wall_secs(), 1_700_000_000);
    assert_eq!(clock.now(), Duration::ZERO);

    clock.sleep(Duration::from_secs(2));
    assert_eq!(clock.now(), Duration::from_secs(2));
    assert_eq!(clock.wall_secs(), 1_700_000_002);
}
