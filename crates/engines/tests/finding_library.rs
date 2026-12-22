// codechi:test zit
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::run_rules_versioned_at;
use rules::RuleOutcome;

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/disk_ports.rs"]
mod disk_ports;

static NEXT_FOLDER: AtomicUsize = AtomicUsize::new(0);

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "engines-finding-library-{}-{}",
            std::process::id(),
            NEXT_FOLDER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn rule_library_and_sample_reach_findings() {
    for (fields, expected_library, expected_sample) in [
        (
            "library = \"BitmapKit\"\nsample = \"Sources/Core/Order.swift\"\n",
            Some("BitmapKit"),
            Some("Sources/Core/Order.swift"),
        ),
        ("", None, None),
    ] {
        let repo = TempFolder::new();
        git_support::git(&repo.0, &["init", "-q"], b"");
        fs::create_dir(repo.0.join("docs")).unwrap();
        fs::write(repo.0.join("tao.toml"), format!(r#"version = 1
owner = "team"
[kits.project]
paths = ["docs/**"]
owner = "team"
[[rule]]
id = "governed-doc-bumped"
engine = "git"
check = "change_adds"
paths = ["docs/**/*.md"]
fix = "f"
params = {{ changed = ["docs/**/*.md"], adds = ["^version: "] }}
{fields}"#)).unwrap();
        fs::write(repo.0.join("docs/A.md"), "---\nversion: 1\n---\nbody\n").unwrap();
        git_support::git(&repo.0, &["add", "tao.toml", "docs/A.md"], b"");
        git_support::git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"], b"");
        let commit = String::from_utf8(git_support::git(&repo.0, &["rev-parse", "HEAD"], b""))
            .unwrap().trim().to_owned();
        fs::write(repo.0.join("docs/A.md"), "---\nversion: 1\n---\nnew body\nbody\n").unwrap();
        let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
        let mut runs = run_rules_versioned_at(&file, &repo.0, &[], Some(&commit), disk_ports::disk_ports()).runs;
        assert_eq!(runs.len(), 1, "{runs:?}");
        let outcome = runs.remove(0).outcome;
        let RuleOutcome::Findings(findings) = outcome else { panic!("expected findings, got {outcome:?}") };
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].library.as_deref(), expected_library, "fields: {fields:?}");
        assert_eq!(findings[0].sample.as_deref(), expected_sample, "fields: {fields:?}");
    }
}
