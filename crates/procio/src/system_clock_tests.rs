// codechi:test zit
use crate::system_clock::SystemClock;

#[test]
fn system_clock_obeys_contract() {
    ports_fakes::clock_contract(SystemClock::default);
}
