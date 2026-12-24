// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::change_adds_of;
use rules::RelPath;

#[test]
fn change_adds_of_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["new"]);
    let files = FakeFiles::new().with_file(top.join("new"), b"one\r\ntwo");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(change_adds_of(top, "HEAD", &|_| true, ports), Ok(vec![
        (RelPath::new("new"), vec![(1, "one".into()), (2, "two".into())]),
    ]));
}

#[test]
fn change_adds_filters_and_empty_hunks() {
    use crate::types::Stop;
    use ports::{AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, FileError, LineRange, Oid};
    use ports_fakes::FilesOp;

    let top = Path::new(FAKE_TOP);
    let base = Oid("abc".into());
    let repo = fake_copy(&[]).with_changes(top, ChangesSince::Revision(base.clone()), Changes {
        paths: ["gone", "out", "empty", "mode", "text"].map(|name| ChangedPath {
            path: name.into(), kind: ChangeKind::Changed,
        }).into(),
        patch: Some("+++ b/empty\n@@ -1 +0,0 @@\n-x\n+++ b/text\n@@ -1,0 +2 @@\n+y\n".into()),
    }).with_added_lines(top, base, vec![
        AddedLines { path: "empty".into(), lines: vec![LineRange { start: 0, end: 0 }] },
        AddedLines { path: "text".into(), lines: vec![LineRange { start: 2, end: 3 }] },
    ]);
    for fail in [false, true] {
        let files = FakeFiles::new().with_file(top.join("empty"), "").with_file(top.join("out"), "x")
            .with_file(top.join("mode"), "same").with_file(top.join("text"), "x\ny\n");
        let files = if fail { files.with_failing_call(FilesOp::ReadNoFollow, 1, FileError::NotFound) } else { files };
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let keep = |path: &RelPath| if fail { path.as_str() == "text" } else { path.as_str() != "out" };
        let got = change_adds_of(top, "HEAD", &keep, ports);
        if fail {
            assert!(matches!(got, Err(Stop::Failed { code: None, ref stderr }) if stderr.contains("text")), "{got:?}");
        } else {
            assert_eq!(got, Ok(vec![
                (RelPath::new("empty"), vec![]), (RelPath::new("mode"), vec![]),
                (RelPath::new("text"), vec![(2, "y".into())]),
            ]));
        }
    }
}
