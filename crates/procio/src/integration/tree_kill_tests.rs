// codechi:test zit
use super::stand_in_os::StandInOs;
use crate::tree::Tree;
use ports::Clock;
use std::time::Duration;
#[cfg(unix)]
use ports_fakes::FakeClock;
#[cfg(windows)]
use crate::os_process::OsProcess;

#[cfg(unix)]
#[test]
fn tree_kill_cases() {
    let mut failed = Vec::new();
    for (name, pid, expected) in [
        ("group", 42, &["kill_group 42 9s"][..]),
        ("no group", 0, &[][..]),
    ] {
        let os = StandInOs::default();
        let tree = Tree::start(&os, pid).unwrap();
        let clock = FakeClock::new(0);
        clock.sleep(Duration::from_secs(9));
        tree.kill(&clock);
        if os.calls.borrow().as_slice() != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(windows)]
struct UnusedClock;

#[cfg(windows)]
impl Clock for UnusedClock {
    fn now(&self) -> Duration { panic!("clock used") }
    fn sleep(&self, _: Duration) { panic!("clock used") }
    fn wall_secs(&self) -> u64 { panic!("clock used") }
}

#[cfg(windows)]
#[test]
fn tree_kill_cases() {
    let os = StandInOs::default();
    let tree = Tree::start(&os, 1, OsProcess(0)).unwrap();
    tree.kill(&UnusedClock);
    assert_eq!(os.calls.borrow().as_slice(), ["create_job", "assign", "resume_threads_of", "terminate"]);
}
