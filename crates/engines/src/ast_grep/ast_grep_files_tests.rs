// codechi:test zut
use super::ast_grep_files;
use crate::types::Stop;
use ports::{Oid, RevisionEntryKind, TrackedEntry, WorkTreeState};
use ports_fakes::{FakeFiles, FakeRepo};
use rules::{Engine, RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn ast_grep_files_cases() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let rule = Rule::new("names", Engine::AstGrep, "names.yml");
    let files = [
        "src/a.js", "src/b.py", "src/.h/d.js", ".github/c.js", ".hidden/a.js", ".b.js", "sub/x.js", "nested/x.js",
    ].iter().fold(FakeFiles::new(), |files, path| files.with_file(folder.join(path), ""))
        .with_file(folder.join("names.yml"), "language: JavaScript\n");
    let repo = |tracked: &[&str], gitlinks: &[&str], untracked: &[&str]| {
        let entry = |path: &&str, kind| TrackedEntry { path: (*path).into(), kind, state: WorkTreeState::CheckedOut };
        let tracked = tracked.iter().map(|path| entry(path, RevisionEntryKind::File))
            .chain(gitlinks.iter().map(|path| entry(path, RevisionEntryKind::NestedRepository)))
            .collect();
        let untracked = untracked.iter().map(|path| (*path).into()).collect();
        FakeRepo::new().with_copy(folder.into(), Oid("abc".into()), tracked, untracked, vec![], vec![])
    };
    let no_engine_file = || Err(Stop::NoFiles { why: "no file its engine checks".into() });
    let none_under = || Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.into() });
    let cases: [(&str, FakeRepo, &[&str], Result<Vec<OsString>, Stop>); 10] = [
        ("whole run keeps every language", repo(&["src/a.js", "src/b.py", ".github/c.js", "src/.h/d.js"], &[], &[]), &[],
            Ok(vec!["./src/a.js".into(), "./src/b.py".into()])),
        ("whole run without the rule language", repo(&["src/b.py"], &[], &[]), &[], no_engine_file()),
        ("narrowed run keeps the rule language", repo(&["src/a.js", "src/b.py"], &[], &[]), &["src"],
            Ok(vec!["./src/a.js".into()])),
        ("narrowed run without the rule language", repo(&["src/b.py"], &[], &[]), &["src"], none_under()),
        ("narrowed run with only a dot-named file of the rule language", repo(&["src/b.py", "src/.h/d.js"], &[], &[]),
            &["src"], none_under()),
        ("every file dot-named", repo(&[".hidden/a.js", ".b.js"], &[], &[]), &[], no_engine_file()),
        ("nothing under only", repo(&["src/a.js"], &[], &[]), &["lib"], none_under()),
        ("outside git", FakeRepo::new(), &[], Err(Stop::Failed { code: None, stderr: "not a working copy".into() })),
        ("submodule contents", repo(&["src/a.js"], &["sub"], &[]), &[], Ok(vec!["./src/a.js".into()])),
        ("untracked nested repository", repo(&[], &[], &["nested/", "src/a.js"]), &[], Ok(vec!["./src/a.js".into()])),
    ];
    let mut failed = Vec::new();
    for (label, repo, only, expected) in &cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ports = crate::EnginePorts { repo, files: &files, ..crate::fake_ports::fake_ports() };
            let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
            assert_eq!(ast_grep_files("language: JavaScript\n", &rule, folder, &only, ports, &[]), *expected, "{label}");
        }));
        if result.is_err() { failed.push(*label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
