// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::PathBuf;

use engines::run_rules_at_base;
use rules::{RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;

struct TempDir(PathBuf);

impl TempDir {
    fn new(path: PathBuf) -> Self {
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(unix)]
#[path = "support/env_guard.rs"]
mod env_guard;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn base_copy_checkout_failure_and_existing_folder() {
    let _lock = LOCK.lock().unwrap();
    let temp = std::env::temp_dir();
    let prefix = format!("cctao-base-{}-", std::process::id());
    let holder = TempDir::new(temp.join(format!("engines-owned-test-{}", std::process::id())));
    let repo = holder.0.join("repo");
    fs::create_dir(&repo).unwrap();
    git_support::git(&repo, &["init", "-q"], b"");
    git_support::git(&repo, &["config", "user.email", "fixture@example.invalid"], b"");
    git_support::git(&repo, &["config", "user.name", "Fixture"], b"");
    fs::write(repo.join("broken.js"), "var broken = 1;\n").unwrap();
    fs::create_dir(repo.join("nested")).unwrap();
    fs::write(repo.join("nested/file.js"), "var nested = 2;\n").unwrap();
    git_support::git(&repo, &["add", "broken.js", "nested/file.js"], b"");
    git_support::git(&repo, &["commit", "-qm", "base"], b"");
    let base = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD"], b""))
        .unwrap().trim().to_owned();
    let blob = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD:broken.js"], b""))
        .unwrap().trim().to_owned();
    fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();
    let tree = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD:nested"], b""))
        .unwrap().trim().to_owned();
    fs::remove_file(repo.join(".git/objects").join(&tree[..2]).join(&tree[2..])).unwrap();
    let rules = RuleFile::parse(
        "version = 1\n\
         [[rule]]\nid = \"first\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n\
         [[rule]]\nid = \"second\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n",
        &repo,
    ).unwrap();
    let ids = ["first".into(), "second".into()];

    let owned = temp.join(format!("{prefix}0"));
    let result = run_rules_at_base(&rules, &repo, &[], &base, &ids, disk_ports::disk_ports(), &mut std::io::sink());
    assert_eq!(result.runs.len(), 2, "checkout failure: {:?}", result.runs);
    for run in &result.runs {
        assert!(matches!(&run.outcome, RuleOutcome::Failed { code: None, stderr, .. }
            if stderr.starts_with(&format!("cannot make the base copy {}: ", owned.display()))),
            "checkout failure: {:?}", run.outcome);
    }
    assert!(fs::read_dir(&temp).unwrap().all(|entry| {
        !entry.unwrap().file_name().to_string_lossy().starts_with(&prefix)
    }), "checkout failure left a base folder");

    let existing = TempDir::new(temp.join(format!("{prefix}1")));
    fs::write(existing.0.join("marker"), "leave whole\n").unwrap();
    let result = run_rules_at_base(&rules, &repo, &[], &base, &ids, disk_ports::disk_ports(), &mut std::io::sink());
    assert_eq!(result.runs.len(), 2, "existing folder: {:?}", result.runs);
    let message = format!("cannot make the base copy {}: ", temp.join(format!("{prefix}2")).display());
    for run in &result.runs {
        assert!(matches!(&run.outcome, RuleOutcome::Failed { code: None, stderr, .. } if stderr.starts_with(&message)),
            "existing folder: {:?}", run.outcome);
    }
    assert_eq!(fs::read_to_string(existing.0.join("marker")).unwrap(), "leave whole\n");
    assert!(fs::read_dir(&temp).unwrap().all(|entry| {
        let entry = entry.unwrap();
        entry.path() == existing.0 || !entry.file_name().to_string_lossy().starts_with(&prefix)
    }), "checkout failure left another base folder");

    #[cfg(unix)]
    {
        let blocked = repo.join("broken.js");
        let _tmp = env_guard::EnvGuard::set("TMPDIR", &blocked);
        let result = run_rules_at_base(&rules, &repo, &[], &base, &ids, disk_ports::disk_ports(), &mut std::io::sink());
        assert_eq!(result.runs.len(), 2);
        for run in result.runs {
            assert!(matches!(&run.outcome, RuleOutcome::Failed { code: None, stderr, .. }
                if stderr == "cannot make the base copy: not a folder"), "{:?}", run.outcome);
        }
    }
}
