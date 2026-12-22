// codechi:test zut
use crate::base_only::base_only;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Oid, RepoError};
use ports_fakes::{FakeRepo, RepoCall};
use rules::RelPath;
use std::path::Path;

#[test]
fn a_changes_error_stops_narrowing() {
    let repo = FakeRepo::new().with_failure(
        RepoCall::Changes,
        RepoError::Failed { message: "bad revision".into(), exit_status: Some(128) },
    );
    assert_eq!(
        base_only(
            Path::new(""),
            &Oid("missing".into()),
            &[RelPath::new("src/lib.rs")],
            EnginePorts { repo: &repo, ..crate::fake_ports::fake_ports() },
        ),
        Err(Stop::Failed { code: Some(128), stderr: "bad revision".into() })
    );
}

#[test]
fn unrestricted_base_needs_no_rename_lookup() {
    assert_eq!(base_only(Path::new(""), &Oid("missing".into()), &[], crate::fake_ports::fake_ports()), Ok(vec![]));
}
