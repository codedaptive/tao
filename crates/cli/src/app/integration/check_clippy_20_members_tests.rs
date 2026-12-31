// codechi:test zit
use super::home::Home;
use crate::app::{run_check, CheckWorld};
use crate::CheckArgs;
use engines::{EnginePorts, EnvVars, ProbeMemo};
use ports::{Cmd, Files, Oid, Output, PathEnv, ProcError};
use ports_fakes::{FakeClock, FakeProcesses, FakeRepo};
use serde_json::Value;
use std::fs;

const RULES: &str = r#"version = 1

[[rule]]
id = "bool-comparison"
engine = "clippy"
check = "clippy::bool_comparison"
fix = "Use the boolean itself."
"#;

const LINT_HELP: &str = "\
Lint checks loaded by this crate:

    name                     default  meaning
    ----                     -------  -------
    clippy::bool-comparison  warn     comparing a variable to a boolean

Lint groups loaded by this crate:

    name         sub-lints
    ----         ---------
    clippy::all  clippy::bool-comparison
";

const CLIPPY_STDERR: &str = "\
error: could not compile `m01` (lib) due to 2 previous errors
error: could not compile `m03` (lib) due to 1 previous error
";

const FIRST_ERRORS: [&str; 20] = [
    "m01: m01/src/lib.rs:3:5: error[E0425]: cannot find value `one` in this scope",
    "m02: m02/src/main.rs:6:13: error[E0433]: failed to resolve: use of undeclared type `Two`",
    "m03: m03/src/lib.rs:1:5: error[E0432]: unresolved import `crate::three`",
    "m04: m04/src/lib.rs:7:17: error[E0412]: cannot find type `Four` in this scope",
    "m05: m05/src/lib.rs:12:11: error[E0599]: no method named `five` found for struct `Kit` in the current scope",
    "m06: m06/src/lib.rs:5:10: error[E0277]: the trait bound `Six: Clone` is not satisfied",
    "m07: m07/src/lib.rs:8:20: error[E0382]: borrow of moved value: `seven`",
    "m08: m08/src/lib.rs:14:9: error[E0499]: cannot borrow `eight` as mutable more than once at a time",
    "m09: m09/src/lib.rs:10:22: error[E0502]: cannot borrow `nine` as immutable because it is also borrowed as mutable",
    "m10: m10/src/lib.rs:17:10: error[E0505]: cannot move out of `ten` because it is borrowed",
    "m11: libs/11/src/lib.rs:2:12: error[E0106]: missing lifetime specifier",
    "m12: libs/12/src/lib.rs:5:9: error[E0423]: expected value, found struct `Twelve`",
    "m13: libs/13/src/lib.rs:3:16: error[E0603]: function `thirteen` is private",
    "m14: libs/14/src/lib.rs:11:7: error[E0616]: field `fourteen` of struct `Kit` is private",
    "m15: libs/15/src/lib.rs:4:6: error[E0404]: expected trait, found struct `Fifteen`",
    "m16: libs/16/src/lib.rs:9:1: error[E0046]: not all trait items implemented, missing: `sixteen`",
    "m17: libs/17/src/lib.rs:13:20: error[E0053]: method `seventeen` has an incompatible type for trait",
    "m18: libs/18/src/lib.rs:6:1: error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate",
    "m19: libs/19/tests/nineteen.rs:2:5: error[E0425]: cannot find function `nineteen` in this scope",
    "m20: libs/20/src/lib.rs:15:11: error[E0004]: non-exhaustive patterns: `Twenty::Other` not covered",
];

fn printed(code: i32, stdout: &str, stderr: &str) -> Result<Output, ProcError> {
    Ok(Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() })
}

fn cargo(cmd: &Cmd, manifest: &str) -> Result<Output, ProcError> {
    let args: Vec<&str> = cmd.args.iter().map(|arg| arg.to_str().unwrap()).collect();
    match args.as_slice() {
        ["clippy", "--version"] => printed(0, "clippy 0.1.95 (0123456789 2026-10-29)\n", ""),
        ["locate-project", ..] => printed(0, manifest, ""),
        ["clippy", "--all-targets", ..] => {
            printed(101, include_str!("../../../tests/fixtures/clippy_20_members/stdout.jsonl"), CLIPPY_STDERR)
        }
        _ => panic!("no answer for cargo {args:?}"),
    }
}

#[test]
fn check_json_of_a_clippy_build_with_20_failed_members_keeps_each_members_first_error() {
    let folder = Home::new();
    let root = host::Disk.resolve_dir(&folder.0).unwrap();
    let manifest = root.join("Cargo.toml");
    fs::write(&manifest, "[workspace]\n").unwrap();
    fs::write(root.join("tao.toml"), RULES).unwrap();

    let program = |name: &str| root.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let manifest = manifest.to_str().unwrap().to_string();
    let processes = FakeProcesses::new()
        .with_program(program("cargo"), move |cmd| cargo(cmd, &manifest))
        .with_program(program("cargo-clippy"), |_| unreachable!())
        .with_program(program("clippy-driver"), |cmd| {
            assert_eq!(cmd.args, ["-W", "help"]);
            printed(0, LINT_HELP, "")
        });
    let repo = FakeRepo::new().with_copy(
        root.clone(), Oid("0".repeat(40)), vec![], vec!["Cargo.toml".into(), "tao.toml".into()], vec![], vec![],
    );
    let env = PathEnv { path: Some(root.clone().into()), pathext: None };
    let (memo, vars, clock) = (ProbeMemo::default(), EnvVars::default(), FakeClock::new(1_795_680_000));
    let ports = EnginePorts {
        repo: &repo, files: &host::Disk, processes: &processes, env: &env, memo: &memo, vars: &vars,
        jobs: None, worker_runs: None,
    };
    let report_ports = report::ReportPorts { repo: &repo, files: &host::Disk, clock: &clock };
    let world = CheckWorld::real(ports, None, &report_ports);

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = run_check(&CheckArgs { json: true, ..CheckArgs::default() }, &root, &world, &mut out, &mut err);
    assert_eq!((exit, String::from_utf8(err).unwrap().as_str()), (5, ""));

    let rendered: Value = serde_json::from_slice(&out).unwrap();
    let tail: Vec<&str> = rendered["failed"][0]["stderr_tail"].as_str().unwrap().lines().collect();
    for line in FIRST_ERRORS {
        assert!(tail.contains(&line), "missing {line:?} in {tail:#?}");
    }
    let expected: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/clippy_20_members/rendered.json")).unwrap();
    assert_eq!(rendered, expected);
}
