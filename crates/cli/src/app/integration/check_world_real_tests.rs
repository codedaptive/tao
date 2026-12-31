// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use crate::app::CheckWorld;
use std::cell::Cell;
use std::time::Duration;

struct CountingClock {
    calls: Cell<u32>,
}

impl ports::Clock for CountingClock {
    fn now(&self) -> Duration {
        Duration::ZERO
    }

    fn sleep(&self, _period: Duration) {}

    fn wall_secs(&self) -> u64 {
        self.calls.set(self.calls.get() + 1);
        1_795_680_000
    }
}

#[test]
fn conditions_absent_variable() {
    assert_eq!((CheckWorld::real(real_ports(), None, real_report_ports()).env)(""), None);
}

#[test]
fn real_world_uses_report_ports_clock() {
    let ports = real_ports();
    let clock = ports_fakes::FakeClock::new(1_795_680_000);
    let report_ports = report::ReportPorts { repo: ports.repo, files: ports.files, clock: &clock };
    let world = CheckWorld::real(ports, None, &report_ports);
    assert_eq!((world.now)(), 1_795_680_000);
}

#[test]
fn both_report_builds_read_the_one_report_ports_clock() {
    let home = super::home::Home::new();
    let counting = CountingClock { calls: Cell::new(0) };
    let ports = real_ports();
    let report_ports = report::ReportPorts { repo: ports.repo, files: ports.files, clock: &counting };
    let world = CheckWorld::real(ports, None, &report_ports);
    let rules = rules::RuleFile::new(home.0.clone());

    (world.build_report)(&rules, Vec::new(), None, Vec::new(), &report::ApprovalCheck::default()).unwrap();
    assert_eq!(counting.calls.get(), 1);

    let oid = report::Oid::parse("c4013cd6f64973bd3ac76121db5d4d5ba8ec4268").unwrap();
    let _result = (world.build_report_compared)(
        &rules,
        Vec::new(),
        (&home.0, &oid),
        Vec::new(),
        Vec::new(),
        &report::ApprovalCheck::default(),
    );
    assert_eq!(counting.calls.get(), 2);
}

#[test]
fn base_copy_cleanup_error_reaches_escaped_stderr() {
    use crate::app::{check_report::check_report, report_to::report_to};
    use ports::{CommitDetails, FileError, Oid, PathEnv, Person};
    use ports_fakes::{FakeFiles, FakeProcesses, FakeRepo, FilesOp};
    use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
    use std::path::Path;

    let top = Path::new(if cfg!(windows) { "C:/work" } else { "/work" });
    let hex = "0123456789abcdef0123456789abcdef01234567";
    let revision = Oid(hex.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "2026-01-01".into() };
    let details = CommitDetails {
        tree: Oid("def".into()), parents: vec![], author: person.clone(), committer: person, message: "base".into(),
    };
    let repo = FakeRepo::new().with_commit(revision.clone(), details, vec![])
        .with_copy(top.into(), revision.clone(), vec![], vec![], vec![], vec![])
        .with_name(hex, revision);
    let files = FakeFiles::new().with_folder(top.join("kit"))
        .with_failing_call(FilesOp::RemoveTempDir, 1, FileError::Other("busy\u{1b}".into()));
    let processes = FakeProcesses::new();
    let env = PathEnv::default();
    let memo = engines::ProbeMemo::default();
    let vars = engines::EnvVars::default();
    let ports = engines::EnginePorts {
        repo: &repo, files: &files, processes: &processes, env: &env, memo: &memo, vars: &vars,
        jobs: None, worker_runs: None,
    };
    let clock = ports_fakes::FakeClock::new(0);
    let report_ports = report::ReportPorts { repo: &repo, files: &files, clock: &clock };
    let world = CheckWorld {
        build_report_compared: &|_, _, (folder, _), _, _, _| {
            Err(report::ReportError::Folder { folder: folder.into(), why: "fixture".into() })
        },
        ..CheckWorld::real(ports, None, &report_ports)
    };
    let mut rules = RuleFile::new(top.into());
    rules.rules.push(Rule::new("first", Engine::Ruff, "E711"));
    let finding = Finding::new("first", (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("a.py"), 1, None, "found", "fix");
    let runs = vec![engines::RuleRun::new("first".into(), Engine::Ruff, RuleOutcome::Findings(vec![finding]), None)];
    let oid = report::Oid::parse(hex).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    report_to(&mut out, &mut err, |_, e| {
        let _ = check_report(&world, &rules, (top, &[]), Some((top, &oid)), false, runs, &report::ApprovalCheck::default(), e);
        0
    });
    let expected = if cfg!(windows) {
        &b"cctao: cannot remove the base copy C:\\fake-temp\\cctao-base-0: busy\\u{1b}\n"[..]
    } else {
        &b"cctao: cannot remove the base copy /fake-temp/cctao-base-0: busy\\u{1b}\n"[..]
    };
    assert!(err.windows(expected.len()).any(|window| window == expected), "{err:?}");
    assert!(!err.contains(&0x1b));
}

#[test]
fn real_world_resolves_repository_and_revision() {
    let home = super::home::Home::new();
    #[cfg(unix)]
    let root = std::fs::canonicalize(&home.0).unwrap();
    #[cfg(not(unix))]
    let root = home.0.clone();
    let mut cmd = procio::Cmd::new("git");
    cmd.cwd = Some(root.clone());
    cmd.env_remove = std::env::vars_os().map(|(name, _)| name).collect();
    cmd.env = vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
        ("HOME".into(), root.clone().into_os_string()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
    ];
    cmd.args = ["init", "-q"].iter().map(|arg| (*arg).into()).collect();
    let init = procio::run(&cmd, &host::SystemClock::new()).unwrap();
    assert_eq!(init.code, Some(0), "git init: {}", String::from_utf8_lossy(&init.stderr));
    cmd.args = ["hash-object", "-t", "commit", "-w", "--stdin"].iter().map(|arg| (*arg).into()).collect();
    cmd.stdin = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor Test <test@example.invalid> 1000000000 +0000\ncommitter Test <test@example.invalid> 1000000000 +0000\n\nfixture\n".to_vec();
    let written = procio::run(&cmd, &host::SystemClock::new()).unwrap();
    assert_eq!(written.code, Some(0), "git hash-object: {}", String::from_utf8_lossy(&written.stderr));
    cmd.stdin.clear();
    cmd.args = ["update-ref", "refs/heads/fixture", "c4013cd6f64973bd3ac76121db5d4d5ba8ec4268"]
        .iter().map(|arg| (*arg).into()).collect();
    let reference = procio::run(&cmd, &host::SystemClock::new()).unwrap();
    assert_eq!(reference.code, Some(0), "git update-ref: {}", String::from_utf8_lossy(&reference.stderr));
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    assert_eq!((world.toplevel)(&root).unwrap(), root);
    assert_eq!(
        (world.rev_parse)(&root, "fixture").unwrap(),
        Some(report::Oid::parse("c4013cd6f64973bd3ac76121db5d4d5ba8ec4268").unwrap()),
    );
}
