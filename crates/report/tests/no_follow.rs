// codechi:test zit
#![cfg(unix)]

mod common;

use common::git_repo::{git, write, GitRepo};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, Severity};
use std::os::unix::fs::symlink;
use std::path::Path;

fn finding(path: &str, line: u32) -> Finding {
    Finding::new(
        "r",
        (Engine::Clippy, Kind::Quality, Severity::Error),
        RelPath::new(path),
        line,
        None,
        "violation",
        "fix",
    )
}

#[test]
fn keep_caused_does_not_follow_links() {
    for (name, base, head, commit_link, expected) in [
        ("symlinked file reads empty", "link.rs", "link.rs", false, vec![]),
        ("dangling link at a rename's old path", "a.rs", "b.rs", false, vec!["b.rs"]),
        ("link committed at the base and unchanged", "link.rs", "link.rs", true, vec![]),
    ] {
        let mut repo = GitRepo::new(name, b"base\n");
        if base == head {
            write(&repo.dir, "target.rs", b"x\n");
            symlink("target.rs", repo.dir.join(head)).unwrap();
        } else {
            git(&repo.dir, &["mv", base, head]);
            symlink("no-such-target", repo.dir.join(base)).unwrap();
        }
        if commit_link {
            git(&repo.dir, &["add", "-A"]);
            git(&repo.dir, &["commit", "-q", "-m", "link"]);
            let output = git(&repo.dir, &["rev-parse", "HEAD"]);
            repo.base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();
        }
        let adapter = repo_git::GitRepo::default();
        let top = ports::Repo::top(&adapter, &repo.dir).unwrap();
        let kept = report::keep_caused(
            vec![finding(head, 1)],
            &[finding(base, 1)],
            &RuleFile::new(top.clone()),
            &top,
            &repo.base,
            Path::new(""),
            &report::ReportPorts { repo: &adapter, files: &host::Disk, clock: &ports_fakes::FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

#[test]
fn keep_caused_does_not_follow_linked_folders_or_read_base_entry_kinds() {
    for (name, base, head, expected) in [
        ("linked-folder-head", "dir/f.rs", "dir/f.rs", vec![]),
        ("linked-folder-base", "dir/f.rs", "dir/f.rs", vec!["dir/f.rs"]),
        ("linked-folder-rename", "sub/a.rs", "b.rs", vec!["b.rs"]),
        ("base-folder", "entry", "entry", vec![]),
        ("base-gitlink", "entry", "entry", vec![]),
    ] {
        let mut repo = GitRepo::new(name, b"base\n");
        match name {
            "linked-folder-head" | "linked-folder-base" => {
                write(&repo.dir, "real/f.rs", b"line\n");
                symlink("real", repo.dir.join("dir")).unwrap();
            }
            "linked-folder-rename" => write(&repo.dir, "sub/a.rs", b"line\n"),
            "base-folder" => write(&repo.dir, "entry/f.rs", b"line\n"),
            "base-gitlink" => {
                let oid = git(&repo.dir, &["rev-parse", "HEAD"]);
                let oid = std::str::from_utf8(&oid).unwrap().trim();
                git(&repo.dir, &["update-index", "--add", "--cacheinfo", "160000", oid, "entry"]);
            }
            _ => unreachable!(),
        }
        if name != "linked-folder-head" {
            if name != "base-gitlink" {
                git(&repo.dir, &["add", "-A"]);
            }
            git(&repo.dir, &["commit", "-q", "-m", "case base"]);
            let output = git(&repo.dir, &["rev-parse", "HEAD"]);
            repo.base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();
        }
        match name {
            "linked-folder-base" => {
                std::fs::remove_file(repo.dir.join("dir")).unwrap();
                write(&repo.dir, "dir/f.rs", b"line\n");
            }
            "linked-folder-rename" => {
                git(&repo.dir, &["mv", "sub/a.rs", "b.rs"]);
                let _ = std::fs::remove_dir(repo.dir.join("sub"));
                symlink("missing", repo.dir.join("sub")).unwrap();
            }
            "base-folder" | "base-gitlink" => {
                if name == "base-folder" {
                    std::fs::remove_dir_all(repo.dir.join("entry")).unwrap();
                }
                write(&repo.dir, "entry", b"");
            }
            _ => {}
        }
        let adapter = repo_git::GitRepo::default();
        let top = ports::Repo::top(&adapter, &repo.dir).unwrap();
        let kept = report::keep_caused(
            vec![finding(head, 1)],
            &[finding(base, 1)],
            &RuleFile::new(top.clone()),
            &top,
            &repo.base,
            Path::new(""),
            &report::ReportPorts { repo: &adapter, files: &host::Disk, clock: &ports_fakes::FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}
