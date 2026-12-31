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
fn ripgrep_check_records_the_applied_limit_not_the_version_probe() {
    let root = std::env::temp_dir().join(format!("engines-zit-worker-rg-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(fs::canonicalize(root).unwrap());
    let root = &fixture.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join("input.txt"), "nothing to match\n").unwrap();
    git_support::git(root, &["add", "input.txt"], b"");
    git_support::git(root, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base"], b"");
    fs::create_dir(root.join("bin")).unwrap();
    let program = root.join("bin/rg");
    fs::write(&program, r##"#!/bin/sh
if [ "$1" = --version ]; then
    printf '%s\n' "$@" > "$0.probe"
    printf 'ripgrep 15.2.0\n'
    exit 0
fi
printf '%s\n' BEGIN "$@" END >> "$0.args"
pwd >> "$0.cwd"
printf '%s\n' "${RAYON_NUM_THREADS-unset}" > "$0.rayon"
count=1
previous=
for arg in "$@"; do
    if [ "$previous" = --threads ]; then count="$arg"; fi
    previous="$arg"
done
i=0
while [ "$i" -lt "$count" ]; do
    (:) &
    i=$((i + 1))
done
wait
printf '%s\n' "$i" >> "$0.count"
exit 1
"##).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(root.join("bin"))
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let path_env = ports::PathEnv { path: Some(path), pathext: None };
    let vars = EnvVars(vec![("RAYON_NUM_THREADS".into(), "2".into())]);
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts {
        env: &path_env, vars: &vars, jobs: Some(3), worker_runs: Some(&workers),
        ..crate::disk_ports::disk_ports()
    };
    let rules = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'text'\nengine = 'ripgrep'\ncheck = 'needle'\nfix = 'f'\n",
        Path::new("."),
    ).unwrap();
    let result = run_rules_versioned_at(&rules, root, &[], None, ports);
    assert_eq!(result.runs.len(), 1);
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]));
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    let args: Vec<_> = args.lines().collect();
    let threads = args.iter().position(|arg| *arg == "--threads").unwrap();
    let separator = args.iter().position(|arg| *arg == "--").unwrap();
    assert_eq!(args[threads + 1], "3");
    assert!(threads + 1 < separator, "{args:?}");
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap(), "3\n");
    assert_eq!(fs::read_to_string(program.with_extension("rayon")).unwrap().trim(), "2");
    assert_eq!(fs::read_to_string(program.with_extension("probe")).unwrap(), "--version\n");
    assert_eq!(*workers.lock().unwrap(), vec![(Engine::Ripgrep, WorkerBound::Limit(3))]);

    fs::remove_file(program.with_extension("args")).unwrap();
    fs::remove_file(program.with_extension("count")).unwrap();
    workers.lock().unwrap().clear();
    let indirect = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'refs'\nengine = 'git'\ncheck = 'line_refs'\nfix = 'f'\n[rule.params]\nextensions = ['txt']\n",
        Path::new("."),
    ).unwrap();
    let result = run_rules_versioned_at(&indirect, root, &[], None, ports);
    assert_eq!(result.runs.len(), 1);
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]));
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    let launches: Vec<_> = args.split("BEGIN\n").filter(|part| !part.is_empty()).collect();
    assert_eq!(launches.len(), 2, "{args}");
    for launch in launches {
        let args: Vec<_> = launch.lines().collect();
        let threads = args.iter().position(|arg| *arg == "--threads").unwrap();
        let separator = args.iter().position(|arg| *arg == "--").unwrap();
        assert_eq!(args[threads + 1], "3");
        assert!(threads + 1 < separator, "{args:?}");
    }
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap(), "3\n3\n");
    let recorded = workers.lock().unwrap();
    assert_eq!(recorded.iter().filter(|(engine, bound)| *engine == Engine::Ripgrep && *bound == WorkerBound::Limit(3)).count(), 2);
    assert!(recorded.iter().any(|(engine, bound)| *engine == Engine::Git && matches!(bound, WorkerBound::Unbounded(_))), "{recorded:?}");
    drop(recorded);

    fs::remove_file(program.with_extension("args")).unwrap();
    fs::remove_file(program.with_extension("count")).unwrap();
    fs::remove_file(program.with_extension("cwd")).unwrap();
    workers.lock().unwrap().clear();
    let result = crate::run_rules_at_base(&rules, root, &[], "HEAD", &["text".to_string()], ports, &mut Vec::new());
    assert_eq!(result.runs.len(), 1);
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]));
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    let args: Vec<_> = args.lines().collect();
    assert_eq!(args.iter().filter(|arg| **arg == "BEGIN").count(), 1);
    let threads = args.iter().position(|arg| *arg == "--threads").unwrap();
    let separator = args.iter().position(|arg| *arg == "--").unwrap();
    assert_eq!(args[threads + 1], "3");
    assert!(threads + 1 < separator);
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap(), "3\n");
    assert_ne!(fs::read_to_string(program.with_extension("cwd")).unwrap().trim(), root.to_str().unwrap());
    assert_eq!(*workers.lock().unwrap(), vec![(Engine::Ripgrep, WorkerBound::Limit(3))]);

    let names: Vec<_> = (0..240).map(|n| format!("{n:03}-{}.txt", "x".repeat(180))).collect();
    for name in &names { fs::write(root.join(name), "nothing to match\n").unwrap(); }
    git_support::git(root, &["add", "--", "*.txt"], b"");
    let memo = crate::ProbeMemo::default();
    let ports = EnginePorts { memo: &memo, ..ports };
    fs::remove_file(program.with_extension("args")).unwrap();
    fs::remove_file(program.with_extension("count")).unwrap();
    workers.lock().unwrap().clear();
    let result = run_rules_versioned_at(&indirect, root, &[], None, ports);
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]));
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    let launches: Vec<_> = args.split("BEGIN\n").filter(|part| !part.is_empty()).collect();
    assert!(launches.len() > 2, "{args}");
    for launch in &launches {
        let args: Vec<_> = launch.lines().collect();
        let threads = args.iter().position(|arg| *arg == "--threads").unwrap();
        let separator = args.iter().position(|arg| *arg == "--").unwrap();
        assert_eq!(args[threads + 1], "3");
        assert!(threads + 1 < separator);
    }
    for name in &names { assert!(args.contains(name), "missing {name}"); }
    let counts = fs::read_to_string(program.with_extension("count")).unwrap();
    assert_eq!(counts.lines().count(), launches.len());
    assert!(counts.lines().all(|count| count == "3"));
    let recorded = workers.lock().unwrap();
    assert_eq!(recorded.iter().filter(|(engine, bound)| *engine == Engine::Ripgrep && *bound == WorkerBound::Limit(3)).count(), launches.len());
}
