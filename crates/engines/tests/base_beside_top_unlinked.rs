// codechi:test zit
#![cfg(unix)]

#[path = "support/disk_ports.rs"]
mod disk_ports;
use engines::run_rules_at_base;
use rules::{RuleFile, RuleOutcome};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[path = "support/git.rs"]
mod git_support;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("engines-beside-unlinked-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root.canonicalize().unwrap())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0.join("a"), fs::Permissions::from_mode(0o700));
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn no_owned_copies() {
    let prefix = format!("cctao-base-{}-", std::process::id());
    let remaining: Vec<_> = fs::read_dir(std::env::temp_dir()).unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name.to_string_lossy().starts_with(&prefix))
        .collect();
    assert!(remaining.is_empty(), "base copies remain: {remaining:?}");
}

#[test]
fn an_unlistable_sibling_parent_fails_every_base_rule_and_cleans_up() {
    let fixture = Fixture::new();
    let repo = fixture.0.join("a/repo");
    let dep = fixture.0.join("a/dep");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir(&dep).unwrap();
    git_support::git(&repo, &["init", "-q"], b"");
    git_support::git(&repo, &["config", "user.email", "fixture@example.invalid"], b"");
    git_support::git(&repo, &["config", "user.name", "Fixture"], b"");
    fs::write(repo.join("file.js"), "var a = 1;\n").unwrap();
    git_support::git(&repo, &["add", "."], b"");
    git_support::git(&repo, &["commit", "-qm", "base"], b"");
    let base = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD"], b"")).unwrap();
    fs::write(repo.join("file.js"), "let a = 2;\n").unwrap();
    git_support::git(&repo, &["add", "."], b"");
    git_support::git(&repo, &["commit", "-qm", "head"], b"");
    let file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"lint\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n[[rule]]\nid = \"length\"\nengine = \"ruff\"\ncheck = \"E501\"\nfix = \"Shorten the line.\"\n",
        &repo,
    ).unwrap();
    fs::set_permissions(fixture.0.join("a"), fs::Permissions::from_mode(0o300)).unwrap();
    let result = run_rules_at_base(&file, &repo, &[], base.trim(), &["lint".into(), "length".into()], disk_ports::disk_ports(), &mut std::io::sink());
    fs::set_permissions(fixture.0.join("a"), fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(result.runs.len(), 2, "{:?}", result.runs);
    for run in &result.runs {
        assert!(matches!(&run.outcome, RuleOutcome::Failed { code: None, stderr, .. }
            if stderr.starts_with("cannot list ")), "{:?}", run.outcome);
    }
    no_owned_copies();
    assert!(dep.is_dir());
}
