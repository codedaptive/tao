// codechi:test zut
use super::Clock;
use std::cell::RefCell;
use std::time::Duration;

struct StandIn {
    periods: RefCell<Vec<Duration>>,
}

impl Clock for StandIn {
    fn now(&self) -> Duration {
        Duration::from_millis(123)
    }

    fn sleep(&self, period: Duration) {
        self.periods.borrow_mut().push(period);
    }

    fn wall_secs(&self) -> u64 {
        42
    }
}

fn read_and_sleep<K: Clock>(clock: K, period: Duration) -> (Duration, u64) {
    let now = clock.now();
    let wall_secs = clock.wall_secs();
    clock.sleep(period);
    (now, wall_secs)
}

#[test]
fn clock_for_ref_forwards_to_referent() {
    let clock = StandIn {
        periods: RefCell::new(Vec::new()),
    };
    assert_eq!(
        read_and_sleep(&clock, Duration::from_millis(5)),
        (Duration::from_millis(123), 42)
    );
    assert_eq!(*clock.periods.borrow(), [Duration::from_millis(5)]);

    let dynamic: &dyn Clock = &clock;
    assert_eq!(
        read_and_sleep(dynamic, Duration::from_millis(9)),
        (Duration::from_millis(123), 42)
    );
    assert_eq!(
        *clock.periods.borrow(),
        [Duration::from_millis(5), Duration::from_millis(9)]
    );
}
