// codechi:test zut
use super::ast_grep_source_files;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp, RepoCall};
use std::path::{Path, PathBuf};

#[test]
fn ast_grep_source_files_cases() {
    let folder = Path::new(FAKE_TOP);
    let rows: [(&str, &[&str], u64, &[u64]); 3] = [
        ("dot-named parts are left out", &["src/a.js", ".github/c.js", "src/.h/d.js"], 1, &[]),
        ("two calls on one memo list once", &["src/a.js"], 1, &[]),
        ("a second call on one memo lstats nothing", &["src/a.js"], 1, &[3, 4]),
    ];
    let mut failed = Vec::new();
    for (label, paths, listings, failing) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = fake_copy(paths);
            let files = paths.iter().fold(FakeFiles::new(), |files, path| files.with_file(folder.join(path), ""));
            let files = failing.iter().fold(files, |files, &call| {
                files.with_failing_call(FilesOp::ReadLinkInfo, call, FileError::NotFound)
            });
            let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
            let got = [ast_grep_source_files(folder, ports), ast_grep_source_files(folder, ports)];
            let want = || Ok(vec![PathBuf::from("src/a.js")]);
            assert_eq!(got, [want(), want()], "{label}");
            assert_eq!(repo.calls(RepoCall::TrackedEntries), listings, "{label}");
            assert_eq!(repo.calls(RepoCall::Top), 1, "{label}");
        }));
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
