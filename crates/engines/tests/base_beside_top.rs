// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/cargo_isolated.rs"]
mod cargo_isolated;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use engines::{availability_in, run_rules_at_base, Availability};
use rules::{Engine, RelPath, RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static SERIAL: Mutex<()> = Mutex::new(());

struct Fixture {
    root: PathBuf,
    log: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let temp = std::env::temp_dir();
        let root = temp.join(format!("engines-beside-top-{}-{name}", std::process::id()));
        let log = temp.join(format!("engines-beside-top-{}-{name}-log", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self { root: fs::canonicalize(root).unwrap(), log }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if self.log.exists() { fs::remove_file(&self.log).unwrap(); }
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn init(repo: &Path) {
    git_support::git(repo, &["init", "-q"], b"");
    git_support::git(repo, &["config", "user.email", "fixture@example.invalid"], b"");
    git_support::git(repo, &["config", "user.name", "Fixture"], b"");
}

fn commit(repo: &Path, message: &str) {
    git_support::git(repo, &["add", "."], b"");
    git_support::git(repo, &["commit", "-qm", message], b"");
}

fn head(repo: &Path) -> String {
    String::from_utf8(git_support::git(repo, &["rev-parse", "HEAD"], b"")).unwrap().trim().to_owned()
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
fn clippy_base_run_reaches_a_path_dependency_beside_the_top() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let fixture = Fixture::new("clippy");
    let dep = fixture.root.join("dep");
    let repo = fixture.root.join("crate");
    fs::create_dir_all(dep.join("src")).unwrap();
    fs::write(dep.join("Cargo.toml"), "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(dep.join("src/lib.rs"), "pub fn value() -> bool { true }\n").unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir(repo.join(".cargo")).unwrap();
    init(&repo);
    fs::write(repo.join("Cargo.toml"), "[package]\nname = \"beside_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\ndep = { path = \"../dep\" }\n[workspace]\n").unwrap();
    fs::write(repo.join(".cargo/config.toml"), "[net]\noffline = true\n").unwrap();
    fs::write(repo.join(".gitignore"), "target/\nCargo.lock\n").unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn compare(v: bool) -> bool { dep::value() && v == true }\n").unwrap();
    fs::write(repo.join("tao.toml"), "version = 1\n[[rule]]\nid = \"lint\"\nengine = \"clippy\"\ncheck = \"clippy::bool_comparison\"\nfix = \"Simplify.\"\n").unwrap();
    commit(&repo, "base");
    let base = head(&repo);
    fs::write(repo.join("src/lib.rs"), "pub fn compare(v: bool) -> bool { dep::value() && v }\n").unwrap();
    commit(&repo, "head");
    let file = read_rule_file::read_rule_file(&repo.join("tao.toml")).unwrap();
    assert_eq!(availability_in(Engine::Clippy, &repo, disk_ports::disk_ports()), Availability::Available, "Clippy");
    let result = run_rules_at_base(&file, &repo, &[], &base, &["lint".into()], cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &fixture.root), &mut std::io::sink());
    no_owned_copies();
    assert!(dep.join("Cargo.toml").is_file());
    assert_eq!(result.runs.len(), 1, "{:?}", result.runs);
    let outcome = &result.runs[0].outcome;
    let RuleOutcome::Findings(findings) = outcome else { panic!("{outcome:?}") };
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, RelPath::new("src/lib.rs"));
}

#[cfg(unix)]
#[test]
fn siblings_beside_the_top_are_linked_but_not_the_top_base_or_missing() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let fixture = Fixture::new("siblings");
    let outer = fixture.root.join("outer");
    fs::create_dir(&outer).unwrap();
    fs::create_dir(fixture.root.join("deep")).unwrap();
    fs::write(fixture.root.join("deep/marker"), "deep whole\n").unwrap();
    let repo = outer.join("repo");
    fs::create_dir(&repo).unwrap();
    init(&repo);
    fs::write(repo.join(".gitignore"), "node_modules/\n").unwrap();
    fs::write(repo.join("a.js"), "var a = 1;\n").unwrap();
    commit(&repo, "base");
    let base = head(&repo);
    fs::write(repo.join("a.js"), "let a = 2;\n").unwrap();
    commit(&repo, "head");
    fs::create_dir(outer.join("dep")).unwrap();
    fs::write(outer.join("dep/marker"), "dep whole\n").unwrap();
    fs::write(outer.join("note.txt"), "note whole\n").unwrap();
    fs::create_dir(outer.join("base")).unwrap();
    fs::write(outer.join("base/marker"), "base whole\n").unwrap();
    symlink(outer.join("nowhere"), outer.join("gone")).unwrap();
    fs::create_dir_all(repo.join("node_modules/.bin")).unwrap();
    let program = repo.join("node_modules/.bin/eslint");
    let script = format!(r#"#!/bin/sh
if [ "$1" = "--version" ]; then echo v10.15.0; exit 0; fi
{{
  pwd -P
  for p in dep note.txt base gone repo; do
    if [ -L "../$p" ]; then echo link; else echo not-link; fi
    if [ -e "../$p" ]; then echo exists; else echo missing; fi
  done
  if [ -L '../../deep' ]; then echo link; else echo not-link; fi
  if [ -e '../../deep' ]; then echo exists; else echo missing; fi
  (cd ../dep && pwd -P)
  cat ../note.txt
  (cd ../base && pwd -P)
}} > '{}'
printf '[]\n'
"#, fixture.log.display());
    fs::write(&program, script).unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = \"lint\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n", &repo).unwrap();
    let result = run_rules_at_base(&file, &repo, &[], &base, &["lint".into()], disk_ports::disk_ports(), &mut std::io::sink());
    no_owned_copies();
    assert_eq!(fs::read_to_string(fixture.root.join("deep/marker")).unwrap(), "deep whole\n");
    assert_eq!(fs::read_to_string(outer.join("dep/marker")).unwrap(), "dep whole\n");
    assert_eq!(fs::read_to_string(outer.join("note.txt")).unwrap(), "note whole\n");
    assert_eq!(fs::read_to_string(outer.join("base/marker")).unwrap(), "base whole\n");
    assert!(fs::symlink_metadata(outer.join("gone")).unwrap().file_type().is_symlink());
    assert_eq!(result.runs.len(), 1, "{:?}", result.runs);
    assert!(matches!(&result.runs[0].outcome, RuleOutcome::Findings(_)), "{:?}", result.runs[0].outcome);
    let observed = fs::read_to_string(&fixture.log).unwrap();
    let lines: Vec<_> = observed.lines().collect();
    assert!(lines.len() >= 13, "{observed}");
    let copy = Path::new(lines[0]);
    assert_eq!(copy.file_name().unwrap(), "base");
    assert!(!copy.parent().unwrap().exists());
    assert_eq!(&lines[1..13], &["link", "exists", "link", "exists", "not-link", "exists", "not-link", "missing", "not-link", "missing", "not-link", "missing"], "{observed}");
    assert_eq!(lines.len(), 16, "{observed}");
    assert_eq!(Path::new(lines[13]), fs::canonicalize(outer.join("dep")).unwrap());
    assert_eq!(lines[14], "note whole");
    assert_eq!(Path::new(lines[15]), copy);
}
