// codechi:test zit
#![cfg(windows)]

#[path = "../../../tests/support/git.rs"]
mod git_support;

use crate::{run_rules_versioned_at, EnginePorts, EnvVars, WorkerBound};
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use rules::{Engine, RuleFile, RuleOutcome};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

struct Isolated<'a> {
    inner: &'a dyn Processes,
    remove: Vec<OsString>,
    vars: Vec<(OsString, OsString)>,
}

impl Processes for Isolated<'_> {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        cmd.env_remove.extend(self.remove.iter().cloned());
        let mut vars = self.vars.clone();
        vars.extend(cmd.env);
        cmd.env = vars;
        self.inner.run(&cmd, env)
    }

    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        self.inner.which(program, env)
    }

    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        self.inner.which_in_dir(dir, name, env)
    }
}

fn receipt(path: &Path) -> Vec<String> {
    fs::read_to_string(path).unwrap().lines().map(|line| {
        let bytes: Vec<u8> = line.as_bytes().chunks_exact(2).map(|pair| {
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        }).collect();
        String::from_utf8(bytes).unwrap()
    }).collect()
}

fn verify_receipt(path: &Path, exe: &Path, root: &Path, caller: Option<&str>) -> Vec<String> {
    let fields = receipt(path);
    assert!(fields.len() >= 7, "{fields:?}");
    assert_eq!(Path::new(&fields[0]), exe);
    assert_eq!(Path::new(&fields[1]), root);
    assert_eq!(&fields[2..7], &[caller.unwrap_or("<unset>"), "<unset>", "<unset>", "<unset>", "<unset>"]);
    fields[7..].to_vec()
}

fn run_case(name: &str, engine: Engine, caller: Option<&str>, jobs: Option<usize>, count: usize) {
    let source = PathBuf::from(std::env::var_os("CCTAO_WORKER_RECORDER")
        .expect("CCTAO_WORKER_RECORDER must name an absolute native recorder executable"));
    assert!(source.is_absolute() && source.is_file(), "invalid CCTAO_WORKER_RECORDER: {}", source.display());
    let path = std::env::temp_dir().join(format!("tao worker fixture {name} {}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let fixture = Fixture(fs::canonicalize(path).unwrap());
    let root = &fixture.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join("input.py"), "value = 1\n").unwrap();
    git_support::git(root, &["add", "input.py"], b"");
    let bin = root.join("private bin");
    fs::create_dir(&bin).unwrap();
    let (program, check) = if engine == Engine::Pylint { ("pylint", "C0121") } else { ("mypy", "attr-defined") };
    let exe = bin.join(format!("{program}.exe"));
    fs::copy(source, &exe).unwrap();
    let exe = fs::canonicalize(exe).unwrap();
    let path_env = PathEnv { path: Some(bin.clone().into_os_string()), pathext: Some(".EXE".into()) };
    let vars = EnvVars(caller.map(|value| ("mYpY_nUm_WoRkErS".into(), value.into())).into_iter().collect());
    let real = crate::disk_ports::disk_ports();
    let mut supplied = vec![("PATH".into(), bin.into_os_string()), ("PATHEXT".into(), ".EXE".into())];
    if let Some(system_root) = std::env::var_os("SystemRoot") { supplied.push(("SystemRoot".into(), system_root)); }
    supplied.extend(vars.0.iter().cloned());
    let isolated = Isolated { inner: real.processes, remove: std::env::vars_os().map(|(name, _)| name).collect(), vars: supplied };
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts { processes: &isolated, env: &path_env, vars: &vars, jobs,
        worker_runs: Some(&workers), ..real };
    let rules = RuleFile::parse(&format!("version = 1\n[[rule]]\nid = 'worker'\nengine = '{program}'\ncheck = '{check}'\nfix = 'f'\n"), Path::new(".")).unwrap();
    let result = run_rules_versioned_at(&rules, root, &[], None, ports);
    assert_eq!(result.runs.len(), 1, "{result:?}");
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]));
    let version = verify_receipt(&exe.with_extension("version"), &exe, root, caller);
    assert_eq!(version, ["--version"]);
    let help = if engine == Engine::Pylint && jobs.is_some() {
        let help = verify_receipt(&exe.with_extension("help"), &exe, root, caller);
        assert_eq!(help, ["--rcfile=nul", "--help"]);
        Some(help)
    } else {
        assert!(!exe.with_extension("help").exists());
        None
    };
    let args = verify_receipt(&exe.with_extension("check"), &exe, root, caller);
    if engine == Engine::Pylint {
        let mut expected = vec!["--persistent=n", "--output-format=json2", "--disable=all",
            "--enable=unknown-option-value,useless-option-value", "--ignore=CVS", "--ignore-patterns=^\\.#",
            "--ignore-paths=", "--enable=C0121", "."];
        if jobs.is_some() { expected.extend(["--jobs", "3"]); }
        assert_eq!(args, expected);
    } else {
        assert_eq!(args, ["--output=json", "--cache-dir=nul", "--enable-error-code=attr-defined",
            "--config-file=", "--", "input.py"]);
    }
    let entries: Vec<_> = fs::read_dir(exe.parent().unwrap()).unwrap().map(|entry| entry.unwrap().path()).collect();
    let mut ids = Vec::new();
    for index in 0..count {
        let fields = receipt(&exe.with_extension(format!("worker-{index}")));
        assert_eq!(fields.len(), 4);
        assert_eq!(Path::new(&fields[0]), exe);
        assert_eq!(Path::new(&fields[1]), root);
        assert_eq!(fields[3], index.to_string());
        assert!(fields[2].parse::<u32>().unwrap() > 0);
        ids.push(fields[2].clone());
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), count);
    assert_eq!(entries.len(), 1 + 2 + usize::from(engine == Engine::Pylint && jobs.is_some()) + count);
    let recorded = workers.lock().unwrap();
    match (jobs, caller) {
        (None, _) => assert!(recorded.is_empty(), "{recorded:?}"),
        (Some(_), Some("8")) => {
            assert_eq!(recorded.len(), 1);
            assert_eq!(recorded[0].0, engine);
            assert!(matches!(&recorded[0].1, WorkerBound::Unbounded(reason) if reason == "caller setting 8 exceeds the allowance"));
        }
        (Some(_), _) => assert_eq!(*recorded, vec![(engine, WorkerBound::Limit(count))]),
    }
    println!("{name}: exe={exe:?} cwd={root:?} caller={caller:?} version={version:?} help={help:?} check={args:?} workers={count} bound={recorded:?}");
}

#[test]
fn pylint_limit() { run_case("pylint_limit", Engine::Pylint, None, Some(3), 3); }
#[test]
fn pylint_no_allowance() { run_case("pylint_no_allowance", Engine::Pylint, None, None, 1); }
#[test]
fn mypy_caller_lower() { run_case("mypy_caller_lower", Engine::Mypy, Some("1"), Some(3), 1); }
#[test]
fn mypy_caller_higher() { run_case("mypy_caller_higher", Engine::Mypy, Some("8"), Some(3), 8); }
