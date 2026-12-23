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
