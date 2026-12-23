// codechi:test zit
#![cfg(windows)]

mod common;

use common::git_repo::{git, write, GitRepo};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, Severity};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn keep_caused_reads_windows_files_without_following_junctions() {
    for (name, path, junction, expected) in [
        ("plain file keeps its line text", "a.rs", false, vec![]),
        ("file under a junction reads empty", "dir/a.rs", true, vec!["dir/a.rs"]),
    ] {
        let mut repo = GitRepo::new(name, b"base\n");
        if junction {
            write(&repo.dir, path, b"base\n");
            git(&repo.dir, &["add", "-A"]);
            git(&repo.dir, &["commit", "-q", "-m", "directory"]);
            let output = git(&repo.dir, &["rev-parse", "HEAD"]);
            repo.base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();
            std::fs::rename(repo.dir.join("dir"), repo.dir.join("real")).unwrap();
            let output = procio::run(&procio::Cmd {
                args: ["/C", "mklink", "/J", "dir", "real"].iter().map(|arg| OsString::from(*arg)).collect(),
                cwd: Some(repo.dir.clone()),
                ..procio::Cmd::new("cmd")
            }, &host::SystemClock::new()).unwrap();
            assert_eq!(output.code, Some(0), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        }
        let finding = Finding::new(
            "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new(path),
            1, None, "violation", "fix",
        );
        let adapter = repo_git::GitRepo::default();
        let top = ports::Repo::top(&adapter, &repo.dir).unwrap();
        let kept = report::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.clone()), &top, &repo.base, Path::new(""),
            &report::ReportPorts { repo: &adapter, files: &host::Disk, clock: &ports_fakes::FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}
