// codechi:test zit
use super::real_ports::real_ports;
use super::super::rule_availability_at::rule_availability_at;
use engines::{Availability, EnginePorts, EnvVars, ProbeMemo};
use ports::{Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses, FakeRepo};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn rule_availability_at_returns_available_for_ruff_on_path() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = if cfg!(windows) { "ruff.exe" } else { "ruff" };
    let processes = FakeProcesses::new().with_program(folder.join(program), |_| {
        Ok(Output { code: Some(0), stdout: b"ruff 0.17.4\n".to_vec(), stderr: vec![] })
    });
    let ports = EnginePorts {
        repo: &FakeRepo::new(),
        files: &FakeFiles::new(),
        processes: &processes,
        env: &PathEnv { path: Some(folder.into()), pathext: None },
        memo: &ProbeMemo::default(),
        vars: &EnvVars::default(),
        jobs: None,
        worker_runs: None,
    };
    assert_eq!(
        rule_availability_at(&Rule::new("q", Engine::Ruff, "F401"), folder, ports),
        Availability::Available,
    );
}

#[test]
fn rule_availability_at_answers_without_a_path_lookup() {
    let rule = Rule::new("t", Engine::Ting, "x");
    assert_eq!(
        rule_availability_at(&rule, Path::new(env!("CARGO_MANIFEST_DIR")), real_ports()),
        Availability::NotAvailable { why: engines::entry_of(Engine::Ting).never.unwrap().to_string() },
    );
    let missing = std::env::temp_dir().join(format!("cctao-rule-availability-missing-{}", std::process::id()));
    let io_error = std::fs::canonicalize(&missing).unwrap_err();
    assert_eq!(
        rule_availability_at(&rule, &missing, real_ports()),
        Availability::NotAvailable {
            why: format!("cannot resolve the rule file's folder {}: {io_error}", missing.display()),
        },
    );
}
