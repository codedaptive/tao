// codechi:test zit
use crate::integration::stop_tests::Script;
use crate::stopped::stopped;
use crate::{Cmd, ProcError};
use ports_fakes::FakeClock;
use std::io::ErrorKind;

#[test]
fn stopped_cases() {
    let mut failed = Vec::new();
    for (name, kind) in [("job", ErrorKind::InvalidInput), ("stream", ErrorKind::BrokenPipe)] {
        let mut child = Script { kill_error: true, ..Script::default() };
        let error = stopped(&mut child, None, &Cmd::new("tool"), kind.into(), &FakeClock::new(0));
        if child.calls != ["kill", "wait"]
            || !matches!(error, ProcError::Spawn { program, io } if program == "tool" && io.kind() == kind)
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
