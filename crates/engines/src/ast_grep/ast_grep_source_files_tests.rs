// codechi:test zut
use super::ast_grep_source_files;
use crate::counted_repo::CountedRepo;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn ast_grep_source_files_cases() {
    let folder = Path::new(FAKE_TOP);
    let rows: [(&str, &[&str], usize); 2] = [
        ("dot-named parts are left out", &["src/a.js", ".github/c.js", "src/.h/d.js"], 1),
        ("two calls on one memo list once", &["src/a.js"], 1),
    ];
    let mut failed = Vec::new();
    for (label, paths, listings) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = CountedRepo { inner: fake_copy(paths), listings: Cell::new(0), untracked: Cell::new(0) };
            let files = paths.iter().fold(FakeFiles::new(), |files, path| files.with_file(folder.join(path), ""));
            let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
            let got = [ast_grep_source_files(folder, ports), ast_grep_source_files(folder, ports)];
            let want = || Ok(vec![PathBuf::from("src/a.js")]);
            assert_eq!(got, [want(), want()], "{label}");
            assert_eq!(repo.listings.get(), listings, "{label}");
        }));
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
