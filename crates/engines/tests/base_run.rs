use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::run_rules_at_base;
use rules::{RelPath, RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
    repo: PathBuf,
    base: String,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "engines-base-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let repo = root.join("repo");
        let nested = root.join("nested-source");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(&nested).unwrap();
        for dir in [&repo, &nested] {
            git_support::git(dir, &["init", "-q"], b"");
            git_support::git(dir, &["config", "user.email", "fixture@example.invalid"], b"");
            git_support::git(dir, &["config", "user.name", "Fixture"], b"");
        }
        fs::write(nested.join("marker"), "nested whole\n").unwrap();
        git_support::git(&nested, &["add", "marker"], b"");
        git_support::git(&nested, &["commit", "-qm", "nested"], b"");
        git_support::git(&repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", nested.to_str().unwrap(), "nested"], b"");
        fs::write(repo.join(".gitignore"), "node_modules/\ncache/\nignored.dat\n").unwrap();
        fs::write(repo.join("old.js"), "base content\n").unwrap();
        fs::write(repo.join("outside.js"), "outside\n").unwrap();
        fs::write(repo.join("legacy"), "base legacy\n").unwrap();
        git_support::git(&repo, &["add", "."], b"");
        git_support::git(&repo, &["commit", "-qm", "base"], b"");
        let base = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD"], b"")).unwrap().trim().to_owned();
        git_support::git(&repo, &["rm", "-q", "legacy"], b"");
        fs::write(repo.join("legacy"), "head legacy\n").unwrap();
        fs::write(repo.join(".gitignore"), "node_modules/\ncache/\nignored.dat\nlegacy\n").unwrap();
        fs::write(repo.join("old.js"), "head content\n").unwrap();
        fs::write(repo.join("added.js"), "added\n").unwrap();
        fs::create_dir(repo.join("cache")).unwrap();
        fs::write(repo.join("cache/marker"), "cache whole\n").unwrap();
        fs::write(repo.join("ignored.dat"), "file whole\n").unwrap();
        fs::create_dir_all(repo.join("node_modules/.bin")).unwrap();
        git_support::git(&repo, &["add", "."], b"");
        git_support::git(&repo, &["commit", "-qm", "head"], b"");
        Self { root, repo, base }
    }

    fn run(&self, only: &[RelPath]) -> engines::CheckedRules {
        let file = RuleFile::parse(
            "version = 1\n[[rule]]\nid = \"lint\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n",
            &self.repo,
        ).unwrap();
        run_rules_at_base(&file, &self.repo, only, &self.base, &["lint".into()])
    }
}

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.root).unwrap(); }
}

#[cfg(unix)]
fn install_eslint(fixture: &Fixture) {
    use std::os::unix::fs::PermissionsExt;
    let program = fixture.repo.join("node_modules/.bin/eslint");
    let log = fixture.root.join("observation");
    let script = format!(r##"#!/bin/sh
if [ "$1" = "--version" ]; then echo v10.15.0; exit 0; fi
{{
  pwd -P
  cat old.js
  if [ -e added.js ]; then echo added; else echo absent; fi
  for p in node_modules cache nested legacy; do
    if [ -L "$p" ]; then echo link; else echo ordinary; fi
  done
  (cd node_modules && pwd -P)
  (cd cache && pwd -P)
  (cd nested && pwd -P)
  cat legacy
}} > '{}'
printf '['
sep=''
for p in old.js outside.js; do
  if [ -f "$p" ]; then
    printf '%s{{"filePath":"%s","messages":[{{"ruleId":"no-var","message":"hit","line":1,"column":1}}],"suppressedMessages":[]}}' "$sep" "$p"
    sep=,
  fi
done
printf ']\n'
"##, log.display());
    fs::write(&program, script).unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn base_copy_links_environment_runs_eslint_and_cleans_up() {
    let fixture = Fixture::new();
    install_eslint(&fixture);
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    let RuleOutcome::Findings(findings) = &result.runs[0].outcome else { panic!("{:?}", result.runs[0].outcome) };
    assert_eq!(findings.len(), 2);
    let observed = fs::read_to_string(fixture.root.join("observation")).unwrap();
    let lines: Vec<_> = observed.lines().collect();
    assert_eq!(lines.len(), 11, "{observed}");
    let copy = Path::new(lines[0]);
    assert_ne!(copy, fixture.repo);
    assert_eq!(copy.parent(), Some(std::env::temp_dir().canonicalize().unwrap().as_path()));
    assert!(copy.file_name().unwrap().to_string_lossy().starts_with("cctao-base-"));
    assert_eq!(&lines[1..7], &["base content", "absent", "link", "link", "link", "ordinary"]);
    assert_eq!(Path::new(lines[7]), fs::canonicalize(fixture.repo.join("node_modules")).unwrap());
    assert_eq!(Path::new(lines[8]), fs::canonicalize(fixture.repo.join("cache")).unwrap());
    assert_eq!(Path::new(lines[9]), fs::canonicalize(fixture.repo.join("nested")).unwrap());
    assert_eq!(lines[10], "base legacy");
    assert!(!copy.exists());
    assert_eq!(fs::read_to_string(fixture.repo.join("cache/marker")).unwrap(), "cache whole\n");
    assert_eq!(fs::read_to_string(fixture.repo.join("nested/marker")).unwrap(), "nested whole\n");
    assert!(fixture.repo.join("node_modules/.bin/eslint").is_file());
}

#[cfg(unix)]
#[test]
fn renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.repo.join("src")).unwrap();
    fs::write(fixture.repo.join("old.js"), "base content\n").unwrap();
    git_support::git(&fixture.repo, &["mv", "old.js", "src/new.js"], b"");
    git_support::git(&fixture.repo, &["add", "src/new.js"], b"");
    git_support::git(&fixture.repo, &["commit", "-qm", "rename"], b"");
    install_eslint(&fixture);
    let result = fixture.run(&[RelPath::new("src")]);
    assert_eq!(result.runs.len(), 1);
    let RuleOutcome::Findings(findings) = &result.runs[0].outcome else { panic!("{:?}", result.runs[0].outcome) };
    assert_eq!(findings.iter().map(|finding| finding.path.clone()).collect::<Vec<_>>(), vec![RelPath::new("old.js")]);
}

#[cfg(windows)]
#[test]
fn windows_base_links_use_junctions_and_hard_links_and_leave_head_whole() {
    let fixture = Fixture::new();
    let log = fixture.root.join("observation");
    let links = fixture.root.join("hardlinks");
    let program = fixture.repo.join("node_modules/.bin/eslint.cmd");
    fs::write(program, format!(
        "@echo off\r\nif \"%1\"==\"--version\" (echo v10.15.0 & exit /b 0)\r\necho %CD%>\"{}\"\r\npowershell -NoProfile -Command \"(Get-Item -Force 'cache').LinkType\" >>\"{}\"\r\nfsutil hardlink list ignored.dat >\"{}\"\r\necho []\r\n",
        log.display(), log.display(), links.display()
    )).unwrap();
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    assert!(matches!(&result.runs[0].outcome, RuleOutcome::Findings(_)), "{:?}", result.runs[0].outcome);
    let observed = fs::read_to_string(log).unwrap();
    let lines: Vec<_> = observed.lines().collect();
    assert_eq!(lines.len(), 2, "{observed}");
    assert_eq!(lines[1].trim(), "Junction");
    let copy = Path::new(lines[0].trim());
    let hardlinks = fs::read_to_string(links).unwrap().to_lowercase();
    for path in [copy.join("ignored.dat"), fixture.repo.join("ignored.dat")] {
        let path = path.to_string_lossy().to_lowercase();
        assert!(hardlinks.contains(&path[2..]), "{hardlinks}");
    }
    assert!(!copy.exists());
    assert_eq!(fs::read_to_string(fixture.repo.join("cache/marker")).unwrap(), "cache whole\n");
    assert_eq!(fs::read_to_string(fixture.repo.join("ignored.dat")).unwrap(), "file whole\n");
}
