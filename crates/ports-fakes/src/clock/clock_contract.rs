use ports::Clock;
use std::time::Duration;

pub fn clock_contract<C: Clock>(make: impl FnOnce() -> C) {
    let clock = make();
    let a = clock.now();
    let b = clock.now();
    assert!(b >= a, "successive readings must not go backwards");

    let period = Duration::from_millis(20);
    clock.sleep(period);
    let c = clock.now();
    assert!(c >= b + period, "sleep must advance time by at least 20 ms");
    clock.sleep(Duration::ZERO);
    assert!(clock.now() >= c, "zero sleep must not move time backwards");

    let w1 = clock.wall_secs();
    assert!(w1 > 1_600_000_000, "wall time must be Unix seconds");
    clock.sleep(period);
    assert!(clock.wall_secs() >= w1, "wall time must not go backwards after sleep");
}
