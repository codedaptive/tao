// codechi:test zit
use host::SystemClock;
use ports_fakes::clock_contract;

#[test]
fn system_clock_obeys_contract() {
    clock_contract(SystemClock::default);
}
