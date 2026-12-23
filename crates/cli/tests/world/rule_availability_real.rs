// codechi:test rit
#![cfg(unix)]

use crate::real_ports::real_ports;
use crate::real_report_ports::real_report_ports;
use cli::{run_baseline_test, BaselineArgs, BaselineWorld};
use procio::{Cmd, Output};
use rules::{CaseFile, Engine, ExpectedFinding, Rule, RuleCases};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const WHY: &str = "periphery 3.0.0 lacks superfluousIgnoreCommand, which cctao uses for this rule; install periphery 3.5.0 or later";

struct Repo(PathBuf);

impl Repo {
    fn new() -> Self {
        let repo = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-rule-availability-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break Self(fs::canonicalize(path).unwrap()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        };
        fs::create_dir(repo.0.join("home")).unwrap();
        fs::create_dir(repo.0.join("stubs")).unwrap();
        let periphery = repo.0.join("stubs/periphery");
        fs::write(&periphery, "#!/bin/sh\ncase \"$1\" in\nversion) printf '3.0.0\\n' ;;\n*) exit 2 ;;\nesac\n").unwrap();
        fs::set_permissions(periphery, fs::Permissions::from_mode(0o755)).unwrap();
        symlink(fs::canonicalize(procio::which("git").unwrap()).unwrap(), repo.0.join("stubs/git")).unwrap();
        fs::write(repo.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "superfluous-ignore"
engine = "periphery"
check = "superfluousIgnoreCommand"
paths = ["**/*.swift"]
fix = "Remove the unnecessary ignore."
[[rule]]
id = "redundant-protocol"
engine = "periphery"
check = "redundantProtocol"
paths = ["**/*.swift"]
fix = "Remove the redundant protocol."
"#).unwrap();
        fs::write(repo.0.join("a.swift"), "struct Example {}\n").unwrap();
        for args in [&["init", "-q"][..], &["add", "a.swift"][..]] {
            let output = repo.run("git", args, false);
            assert_eq!(output.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        repo
    }

    fn run(&self, program: &str, args: &[&str], child: bool) -> Output {
        let path = std::env::join_paths([self.0.join("stubs"), PathBuf::from("/usr/bin"), PathBuf::from("/bin")]).unwrap();
        let mut env = vec![
            ("PATH".into(), path),
            ("HOME".into(), self.0.join("home").into_os_string()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
            ("GIT_CEILING_DIRECTORIES".into(), self.0.parent().unwrap().into()),
        ];
        if child {
            env.push(("CCTAO_RULE_AVAILABILITY_CHILD".into(), "1".into()));
        }
        procio::run(
            &Cmd {
                args: args.iter().map(OsString::from).collect(),
                cwd: Some(self.0.clone()),
                env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
                env,
                ..Cmd::new(program)
            },
            &host::SystemClock::new(),
        )
        .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rules_list_per_rule_availability() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules", "--json"], false);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let rows = report["rules"].as_array().unwrap();
    for (id, available, why) in [
        ("superfluous-ignore", false, json!(WHY)),
        ("redundant-protocol", true, Value::Null),
    ] {
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        assert_eq!(row["available"], available, "{id}: {row}");
        assert_eq!(row["why"], why, "{id}: {row}");
    }
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules"], false);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    for (id, ending) in [
        ("superfluous-ignore", format!("not available: {WHY}")),
        ("redundant-protocol", "available".to_string()),
    ] {
        let line = text.lines().find(|line| line.trim_start().starts_with(&format!("{id}  "))).unwrap();
        assert!(line.ends_with(&ending), "{id}: {line}");
    }
}

#[test]
fn baseline_reports_per_rule_availability() {
    let repo = Repo::new();
    let exe = std::env::current_exe().unwrap();
    let output = repo.run(exe.to_str().unwrap(), &[
        "--ignored", "--exact", "rule_availability_real::baseline_child", "--nocapture", "--test-threads=1",
    ], true);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.code, Some(3), "stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("test@1 superfluous-ignore (periphery): not available\n"), "{stdout}");
    for case in ["failing", "passing"] {
        assert!(stdout.lines().any(|line| line == format!("  {case}: not available: {WHY}")), "{stdout}");
    }
}

#[test]
#[ignore]
fn baseline_child() {
    if std::env::var_os("CCTAO_RULE_AVAILABILITY_CHILD").is_none() {
        return;
    }
    let mut rule = Rule::new("superfluous-ignore", Engine::Periphery, "superfluousIgnoreCommand");
    rule.paths = vec!["**/*.swift".into()];
    rule.embedded_cases = Some(RuleCases {
        failing: vec![CaseFile { path: "a.swift".into(), text: "struct Bad {}\n" }],
        passing: vec![CaseFile { path: "a.swift".into(), text: "struct Good {}\n" }],
        expected: ExpectedFinding { rule_id: "superfluous-ignore".into(), path: "a.swift".into(), line: 1 },
    });
    let rules_of = |_: &str| Ok(vec![rule.clone()]);
    let world = BaselineWorld { rules_of: &rules_of, ..BaselineWorld::real(real_ports(), real_report_ports()) };
    let args = BaselineArgs { set: Some("test@1".into()), json: false };
    let exit = run_baseline_test(&args, &world, &mut std::io::stdout(), &mut std::io::stderr());
    std::process::exit(i32::from(exit));
}
