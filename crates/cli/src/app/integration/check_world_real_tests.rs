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
