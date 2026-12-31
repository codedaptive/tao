// codechi:test zit
use super::home::Home;
use crate::app::{run_check, CheckWorld};
use crate::CheckArgs;
use engines::{EnginePorts, EnvVars, ProbeMemo};
use ports::{CommitDetails, Files, Oid, Output, PathEnv, Person};
use ports_fakes::{FakeClock, FakeProcesses, FakeRepo};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

const BASE: &str = "234f04cf06c8a4649f741431a645849e5496494c";
const PATH: &str = "crates/cli/src/symbol_verbs/move/move_ts_config_integration.rs";
const MESSAGE: &str = "using a non-octal value to set unix file permissions";
const SUMMARY: &str = "error: could not compile `cli` (lib test) due to 1 previous error; 188 warnings emitted";
const RULES: [(&str, &str); 14] = [
    ("clippy-warnings", "warnings"),
    ("house-no-as-conversions-rust", "clippy::as_conversions"),
    ("house-no-expect-rust", "clippy::expect_used"),
    ("house-no-let-and-return-rust", "clippy::let_and_return"),
    ("house-no-print-stdout-rust", "clippy::print_stdout"),
    ("house-no-unsafe-rust", "unsafe_code"),
    ("house-no-unwrap-rust", "clippy::unwrap_used"),
    ("rust-allow-without-reason", "clippy::allow_attributes_without_reason"),
    ("rust-dbg", "clippy::dbg_macro"),
    ("rust-dead-code", "dead_code"),
    ("rust-deprecated", "deprecated"),
    ("rust-nesting", "clippy::excessive_nesting"),
    ("rust-unused-imports", "unused_imports"),
    ("rust-unused-variables", "unused_variables"),
];

#[test]
fn check_clippy_first_error_for_each_scope() {
    let mut results = Vec::new();
    for scope in ["crates/cli", "crates/cli/src/savings", "crates/cli/src/symbol_verbs/move"] {
        let folder = Home::new();
        let root = host::Disk.resolve_dir(&folder.0).unwrap();
        fs::create_dir_all(root.join("crates/cli/src/savings")).unwrap();
        fs::create_dir_all(root.join("crates/cli/src/symbol_verbs/move")).unwrap();
        fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = [\"crates/cli\"]\n").unwrap();
        fs::write(root.join("crates/cli/Cargo.toml"), "[package]\nname = \"cli\"\nversion = \"0.1.0\"\n").unwrap();
        fs::write(root.join("crates/cli/src/savings/mod.rs"), "").unwrap();
        fs::write(root.join(PATH), "").unwrap();
        let mut rules = String::from("version = 1\n");
        let mut help = String::from("Lint checks loaded by this crate:\n\n    name default meaning\n    ---- ------- -------\n");
        for (id, check) in RULES {
            rules.push_str(&format!("\n[[rule]]\nid = \"{id}\"\nengine = \"clippy\"\ncheck = \"{check}\"\npaths = [\"**/*.rs\"]\nfix = \"Fix it.\"\n"));
            if check != "warnings" {
                help.push_str(&format!("    {check} warn lint\n"));
            }
        }
        help.push_str("\nLint groups loaded by this crate:\n\n    name sub-lints\n    ---- ---------\n    clippy::all clippy::unwrap_used\n");
        fs::write(root.join("tao.toml"), &rules).unwrap();
        let manifest = root.join("Cargo.toml").to_string_lossy().into_owned();
        let metadata = json!({
            "packages": [{"name":"cli", "id":"cli", "manifest_path":root.join("crates/cli/Cargo.toml"), "dependencies":[]}],
            "workspace_default_members": ["cli"]
        }).to_string();
        let diagnostic = format!("{}\n{}\n", json!({
            "reason":"compiler-message", "package_id":"path+file:///repo/crates/cli#cli@0.1.0",
            "message":{"level":"error", "message":MESSAGE, "code":{"code":"clippy::non_octal_unix_permissions"},
                "spans":[{"file_name":PATH, "line_start":94, "column_start":93, "is_primary":true}]}
        }), json!({"reason":"build-finished", "success":false}));
        let program = |name: &str| root.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        let commands = Rc::new(RefCell::new(Vec::<Vec<String>>::new()));
        let seen = Rc::clone(&commands);
        let processes = FakeProcesses::new()
            .with_program(program("cargo"), move |cmd| {
                let args: Vec<&str> = cmd.args.iter().map(|arg| arg.to_str().unwrap()).collect();
                if args.starts_with(&["clippy", "--all-targets"]) {
                    seen.borrow_mut().push(args.iter().map(|arg| (*arg).to_owned()).collect());
                }
                let (code, stdout, stderr) = match args.as_slice() {
                    ["clippy", "--version"] => (0, "clippy 0.1.95 (0123456789 2026-10-29)\n", ""),
                    ["locate-project", ..] => (0, manifest.as_str(), ""),
                    ["metadata", ..] => (0, metadata.as_str(), ""),
                    ["clippy", "--all-targets", ..] => (101, diagnostic.as_str(), SUMMARY),
                    _ => panic!("no answer for cargo {args:?}"),
                };
                Ok(Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() })
            })
            .with_program(program("cargo-clippy"), |_| unreachable!())
            .with_program(program("clippy-driver"), move |_| {
                Ok(Output { code: Some(0), stdout: help.clone().into_bytes(), stderr: vec![] })
            });
        let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
        let details = CommitDetails { tree: Oid("tree".into()), parents: vec![], author: person.clone(), committer: person, message: "base".into() };
        let id = Oid(BASE.into());
        let repo = FakeRepo::new().with_commit(id.clone(), details, vec![("tao.toml".into(), rules.into_bytes())])
            .with_name(BASE, id.clone())
            .with_copy(root.clone(), id, vec![], vec!["Cargo.toml".into(), "tao.toml".into(), "crates/cli/Cargo.toml".into(), "crates/cli/src/savings/mod.rs".into(), PATH.into()], vec![], vec![]);
        let env = PathEnv { path: Some(root.clone().into()), pathext: None };
        let (memo, vars, clock) = (ProbeMemo::default(), EnvVars::default(), FakeClock::new(1_795_680_000));
        let ports = EnginePorts {
            repo: &repo, files: &host::Disk, processes: &processes, env: &env, memo: &memo, vars: &vars,
            jobs: None, worker_runs: None,
        };
        let report_ports = report::ReportPorts { repo: &repo, files: &host::Disk, clock: &clock };
        let world = CheckWorld { home: &|| None, env: &|_| None, ..CheckWorld::real(ports, None, &report_ports) };
        let args = CheckArgs { json: true, rules: Some(PathBuf::from("tao.toml")), base: Some(BASE.into()), paths: vec![scope.into()], ..CheckArgs::default() };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_check(&args, &root, &world, &mut out, &mut err);
        let stdout = String::from_utf8(out).unwrap();
        let stderr = String::from_utf8(err).unwrap();
        println!("scope: {scope}\nstatus: {status}\nstdout:\n{stdout}\nstderr:\n{stderr}");
        results.push((scope, status, stdout, stderr, commands.borrow().clone()));
    }
    for (scope, status, stdout, stderr, commands) in results {
        let mut tails: Vec<Vec<&str>> = commands.iter().map(|args| {
            let marker = args.iter().position(|arg| arg == "--").unwrap();
            let mut tail: Vec<&str> = args[marker + 1..].iter().map(String::as_str).collect();
            tail.sort_unstable();
            tail
        }).collect();
        let mut expected = vec![vec!["--warn=warnings"], vec![
            "--force-warn=clippy::as_conversions",
            "--force-warn=clippy::expect_used",
            "--force-warn=clippy::let_and_return",
            "--force-warn=clippy::print_stdout",
            "--force-warn=unsafe_code",
            "--force-warn=clippy::unwrap_used",
            "--force-warn=clippy::allow_attributes_without_reason",
            "--force-warn=clippy::dbg_macro",
            "--force-warn=dead_code",
            "--force-warn=deprecated",
            "--force-warn=clippy::excessive_nesting",
            "--force-warn=unused_imports",
            "--force-warn=unused_variables",
        ]];
        for flags in &mut expected { flags.sort_unstable(); }
        tails.sort_unstable();
        expected.sort_unstable();
        assert_eq!(tails, expected, "{scope}: {commands:?}");
        assert!(commands.iter().all(|args| args.windows(2).any(|pair| pair == ["-p", "cli"])), "{scope}: {commands:?}");
        assert_eq!(status, 5, "{scope}: {stdout}");
        assert_eq!(stderr, "", "{scope}");
        let report: Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(report["base"], BASE, "{scope}");
        assert_eq!(report["base_mode"], "compare", "{scope}");
        let failed = report["failed"].as_array().unwrap();
        let actual: BTreeSet<&str> = failed.iter().map(|item| item["rule"].as_str().unwrap()).collect();
        let expected: BTreeSet<&str> = RULES.iter().map(|(id, _)| *id).collect();
        assert_eq!(failed.len(), 14, "{scope}: {stdout}");
        assert_eq!(actual, expected, "{scope}");
        for item in failed {
            assert_eq!(item["engine"], "clippy", "{scope}: {item}");
            assert_eq!(item["code"], 101, "{scope}: {item}");
            let tail = item["stderr_tail"].as_str().unwrap();
            assert!(tail.contains(&format!("{PATH}:94:93: error[clippy::non_octal_unix_permissions]: {MESSAGE}")), "{scope}: {item}");
            assert!(tail.contains(SUMMARY), "{scope}: {item}");
        }
    }
}
