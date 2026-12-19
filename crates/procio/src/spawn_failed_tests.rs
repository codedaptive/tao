// codechi:test zut
use crate::spawn_failed::spawn_failed;
use crate::{Cmd, ProcError};
use std::io::ErrorKind;

#[test]
fn spawn_failed_cases() {
    let mut failed = Vec::new();
    for (name, kind) in [("tool", ErrorKind::NotFound), ("bin/app", ErrorKind::PermissionDenied)] {
        let error = spawn_failed(&Cmd::new(name), kind.into());
        if !matches!(error, ProcError::Spawn { program, io } if program == name && io.kind() == kind) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
