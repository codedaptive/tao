// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::co_change_of;
use rules::RelPath;

#[test]
fn co_change_of_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["new"]);
    for (bytes, line) in [(b"one".as_slice(), Some(1)), (b"", None), (b"a\0b", None)] {
        let files = FakeFiles::new().with_file(top.join("new"), bytes);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(co_change_of(top, "HEAD", &|_| true, ports), Ok(vec![(RelPath::new("new"), line, None)]));
    }
}

#[test]
fn co_change_repository_errors() {
    use crate::types::Stop;
    use ports::{Changes, ChangesSince, Oid, RepoError};
    use ports_fakes::RepoCall;

    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(top);
    for call in [RepoCall::Top, RepoCall::ResolveRevision, RepoCall::Changes, RepoCall::UntrackedEntries] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Failed { message: "index".into(), exit_status: Some(128) });
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(co_change_of(top, "HEAD", &|_| true, ports),
            Err(Stop::Failed { code: Some(128), stderr: "index".into() }), "{call:?}");
    }
    for (base, patch, why) in [
        ("bad", None, "not a revision"),
        ("HEAD", None, "could not be read"),
        ("HEAD", Some("@@ malformed"), "could not be parsed"),
    ] {
        let repo = fake_copy(&[]).with_changes(top, ChangesSince::Revision(Oid("abc".into())),
            Changes { paths: vec![], patch: patch.map(String::from) });
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let Err(Stop::Failed { code: None, stderr }) = co_change_of(top, base, &|_| true, ports) else { panic!("{why}") };
        assert!(stderr.contains(base) && stderr.contains(why), "{stderr}");
    }
}

#[test]
fn co_change_first_addition_and_untracked_reads() {
    use crate::types::Stop;
    use ports::{ChangeKind, ChangedPath, Changes, ChangesSince, FileError, Oid};
    use ports_fakes::FilesOp;

    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["new", "dir"]).with_changes(top, ChangesSince::Revision(Oid("abc".into())), Changes {
        paths: vec![ChangedPath { path: "a".into(), kind: ChangeKind::Changed }],
        patch: Some("+++ b/a\n@@ -2,0 +3 @@\n+x\n@@ -5,0 +7 @@\n+y\n".into()),
    });
    for keep in [false, true] {
        let files = FakeFiles::new().with_folder(top.join("dir")).with_file(top.join("new"), "text")
            .with_failing_call(FilesOp::ReadNoFollow, 1, FileError::NotFound);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let got = co_change_of(top, "HEAD", &|path| keep || path.as_str() != "new", ports);
        if keep {
            assert!(matches!(got, Err(Stop::Failed { code: None, ref stderr }) if stderr.contains("new")), "{got:?}");
        } else {
            assert_eq!(got, Ok(vec![(RelPath::new("a"), Some(3), Some(ChangeKind::Changed)), (RelPath::new("dir"), None, None), (RelPath::new("new"), None, None)]));
        }
    }
}

#[test]
fn co_change_names_an_unreadable_nested_untracked_file_raw() {
    use crate::types::Stop;
    use ports::FileError;
    use ports_fakes::FilesOp;
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a/b/c.txt"]);
    let files = FakeFiles::new().with_file(top.join("a/b/c.txt"), "x\ny\n")
        .with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let expected = if cfg!(windows) { "cannot read C:/work\\a\\b\\c.txt: permission denied" } else { "cannot read /work/a/b/c.txt: permission denied" };
    assert_eq!(co_change_of(top, "HEAD", &|_| true, ports), Err(Stop::Failed { code: None, stderr: expected.into() }));
}
