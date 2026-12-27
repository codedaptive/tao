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
    assert_eq!(change_adds_of(top, "HEAD", &|_| true, ports), Ok((vec![
        (RelPath::new("new"), vec![(1, "one".into()), (2, "two".into())]),
    ], vec![])));
}

#[test]
fn change_adds_identifies_changed_files_without_ranges() {
    use ports::{AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, LineRange, Oid};
    let top = Path::new(FAKE_TOP);
    let base = Oid("abc".into());
    let repo = fake_copy(&["untracked_empty", "untracked_text"]).with_changes(top, ChangesSince::Revision(base.clone()), Changes {
        paths: vec![
            ChangedPath { path: "changed_empty".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "changed_text".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "added_empty".into(), kind: ChangeKind::Added },
            ChangedPath { path: "added_text".into(), kind: ChangeKind::Added },
            ChangedPath { path: "rejected".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "renamed".into(), kind: ChangeKind::Renamed { from: "former".into() } },
        ],
        patch: Some(String::new()),
    }).with_added_lines(top, base, vec![
        AddedLines { path: "changed_text".into(), lines: vec![LineRange { start: 1, end: 2 }] },
        AddedLines { path: "added_text".into(), lines: vec![LineRange { start: 1, end: 2 }] },
    ]);
    let files = FakeFiles::new()
        .with_file(top.join("changed_empty"), "")
        .with_file(top.join("changed_text"), "line\n")
        .with_file(top.join("added_empty"), "")
        .with_file(top.join("added_text"), "line\n")
        .with_file(top.join("rejected"), "")
        .with_file(top.join("renamed"), "")
        .with_file(top.join("untracked_empty"), "")
        .with_file(top.join("untracked_text"), "line\n");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let got = change_adds_of(top, "HEAD", &|path| path.as_str() != "rejected", ports);
    assert_eq!(got, Ok((vec![
        (RelPath::new("added_empty"), vec![]),
        (RelPath::new("added_text"), vec![(1, "line".into())]),
        (RelPath::new("changed_empty"), vec![]),
        (RelPath::new("changed_text"), vec![(1, "line".into())]),
        (RelPath::new("renamed"), vec![]),
        (RelPath::new("untracked_empty"), vec![]),
        (RelPath::new("untracked_text"), vec![(1, "line".into())]),
    ], vec![RelPath::new("changed_empty"), RelPath::new("renamed")])));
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
        AddedLines { path: "empty".into(), lines: vec![] },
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
            assert_eq!(got, Ok((vec![
                (RelPath::new("empty"), vec![]), (RelPath::new("mode"), vec![]),
                (RelPath::new("text"), vec![(2, "y".into())]),
            ], vec![RelPath::new("empty"), RelPath::new("mode")])));
        }
    }
}

#[test]
fn change_adds_names_an_unreadable_nested_file_raw() {
    use crate::types::Stop;
    use ports::{AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, FileError, LineRange, Oid};
    use ports_fakes::FilesOp;
    let top = Path::new(FAKE_TOP);
    let base = Oid("abc".into());
    let repo = fake_copy(&[]).with_changes(top, ChangesSince::Revision(base.clone()), Changes {
        paths: vec![ChangedPath { path: "a/b/c.txt".into(), kind: ChangeKind::Changed }],
        patch: Some("+++ b/a/b/c.txt\n@@ -1,0 +1 @@\n+x\n".into()),
    }).with_added_lines(top, base, vec![AddedLines { path: "a/b/c.txt".into(), lines: vec![LineRange { start: 1, end: 2 }] }]);
    let files = FakeFiles::new().with_file(top.join("a/b/c.txt"), "x\ny\n")
        .with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let expected = if cfg!(windows) { "cannot read C:/work\\a\\b\\c.txt: permission denied" } else { "cannot read /work/a/b/c.txt: permission denied" };
    assert_eq!(change_adds_of(top, "HEAD", &|_| true, ports), Err(Stop::Failed { code: None, stderr: expected.into() }));
}
