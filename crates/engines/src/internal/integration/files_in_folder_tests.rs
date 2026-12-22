// codechi:test zit
//! Folder listings exclude tracked paths reached through a symlinked folder.

use crate::files_in_folder::files_in_folder;
use crate::types::Stop;
use rules::RelPath;
use crate::integration::link_folder::link_folder;
use std::fs;
use std::path::PathBuf;

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-folder-files-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn files_in_folder_distinguishes_listing_failure_from_no_repository() {
    let mut failed = Vec::new();
    for (name, broken_index) in [("broken index", true), ("no repository", false)] {
        let row = std::panic::catch_unwind(|| {
            let dir = TempDir::new(name);
            if broken_index {
                git_support::git(&dir.0, &["init", "-q"], b"");
                fs::write(dir.0.join(".git/index"), "broken").unwrap();
                assert!(matches!(files_in_folder(&dir.0, crate::disk_ports::disk_ports()), Err(Stop::Failed { code: Some(128), stderr })
                    if stderr.contains("index file smaller than expected")), "{name}");
            } else {
                assert_eq!(files_in_folder(&dir.0, crate::disk_ports::disk_ports()), Ok(None), "{name}");
            }
        });
        if row.is_err() { failed.push(name); } else { eprintln!("{name}: passed"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn files_in_folder_excludes_files_under_a_symlinked_folder() {
    let repo = TempDir::new("repo");
    let outside = TempDir::new("outside");
    let root = &repo.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::create_dir(root.join("real")).unwrap();
    fs::create_dir(root.join("pkg")).unwrap();
    fs::write(root.join("real/keep.py"), "keep\n").unwrap();
    fs::write(root.join("pkg/a.py"), "tracked\n").unwrap();
    git_support::git(root, &["add", "-A"], b"");
    git_support::git(root, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"], b"");
    fs::remove_dir_all(root.join("pkg")).unwrap();
    fs::write(outside.0.join("a.py"), "outside\n").unwrap();
    link_folder(&outside.0, &root.join("pkg"));

    assert_eq!(files_in_folder(root, crate::disk_ports::disk_ports()), Ok(Some(vec![RelPath::new("real/keep.py")])));
}
