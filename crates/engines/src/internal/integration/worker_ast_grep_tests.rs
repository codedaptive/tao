// codechi:test zit

#![cfg(unix)]

#[path = "../../../tests/support/git.rs"]
mod git_support;

use crate::{run_rules_versioned_at, EnginePorts, EnvVars, WorkerBound};
use rules::{Engine, RuleFile, RuleOutcome};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn grouped_ast_grep_reports_its_approximate_worker_control_once() {
    let path = std::env::temp_dir().join(format!("engines-worker-ast-group-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let fixture = Fixture(fs::canonicalize(path).unwrap());
    let root = &fixture.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join("input.rs"), "fn example() {}\n").unwrap();
    fs::write(root.join("rule.yml"), "id: fixture\nlanguage: Rust\nrule:\n  pattern: '$A'\n").unwrap();
    git_support::git(root, &["add", "input.rs", "rule.yml"], b"");
    git_support::git(root, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base"], b"");
    fs::create_dir(root.join("bin")).unwrap();
    let program = root.join("bin/ast-grep");
    fs::write(&program, r#"#!/bin/sh
for arg in "$@"; do
    case "$arg" in
        --version) printf '%s\n' "$@" > "$0.version"; printf 'ast-grep 0.51.0\n'; exit 0 ;;
        --help) printf '%s\n' "$@" > "$0.help"; printf '%s\n' '--threads N'; exit 0 ;;
    esac
done
printf '%s\n' BEGIN "$@" END >> "$0.args"
pwd >> "$0.cwd"
printf '%s\n' "${RAYON_NUM_THREADS-unset}" >> "$0.env"
count=1
previous=
for arg in "$@"; do
    if [ "$previous" = --threads ]; then count=$arg; fi
    previous=$arg
done
i=0
while [ "$i" -lt "$count" ]; do
    (:) &
    i=$((i + 1))
done
wait
printf '%s\n' "$i" >> "$0.count"
"#).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(root.join("bin"))
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let path_env = ports::PathEnv { path: Some(path), pathext: None };
    let vars = EnvVars(std::env::vars_os().filter(|(name, _)| name != "RAYON_NUM_THREADS").collect());
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts { env: &path_env, vars: &vars, jobs: Some(3), worker_runs: Some(&workers),
        ..crate::disk_ports::disk_ports() };
    let rules = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'first'\nengine = 'ast-grep'\ncheck = 'rule.yml'\nfix = 'f'\n\
         [[rule]]\nid = 'second'\nengine = 'ast-grep'\ncheck = 'rule.yml'\nfix = 'f'\n",
        Path::new("."),
    ).unwrap();
    for at_base in [false, true] {
    if at_base {
        for extension in ["args", "count", "cwd", "env"] { fs::remove_file(program.with_extension(extension)).unwrap(); }
        workers.lock().unwrap().clear();
    }
    let result = if at_base {
        crate::run_rules_at_base(&rules, root, &[], "HEAD", &["first".to_string(), "second".to_string()], ports, &mut Vec::new())
    } else {
        run_rules_versioned_at(&rules, root, &[], None, ports)
    };
    assert_eq!(result.runs.len(), 2);
    assert!(result.runs.iter().all(|run| run.outcome == RuleOutcome::Findings(vec![])));
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    assert_eq!(args.matches("BEGIN\n").count(), 1, "{args}");
    let args: Vec<_> = args.lines().collect();
    let threads = args.iter().position(|arg| *arg == "--threads").unwrap();
    assert_eq!(args[threads + 1], "3");
    if let Some(separator) = args.iter().position(|arg| *arg == "--") { assert!(threads + 1 < separator); }
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap(), "3\n");
    let cwd = fs::read_to_string(program.with_extension("cwd")).unwrap();
    assert_eq!(cwd.trim() == root.to_str().unwrap(), !at_base, "{cwd}");
    assert_eq!(fs::read_to_string(program.with_extension("env")).unwrap(), "3\n");
    assert!(!fs::read_to_string(program.with_extension("version")).unwrap().contains("--threads"));
    let recorded = workers.lock().unwrap();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].0, Engine::AstGrep);
    assert!(matches!(&recorded[0].1, WorkerBound::Unbounded(reason) if reason.contains('3')));
    }
}
