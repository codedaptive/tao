// codechi:test zut
use super::{run_cargo_audit, CARGO_AUDIT};
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::{EnginePorts, EnvVars, HOME_VAR};
use ports::{Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_cargo_audit_uses_the_supplied_home_and_database() {
    let folder = Path::new(FAKE_TOP);
    let home = folder.join("cargo-home");
    let db = home.join("advisory-db");
    let vars = EnvVars(vec![("CARGO_HOME".into(), home.into())]);
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "cargo-audit.exe" } else { "cargo-audit" };
    let processes = FakeProcesses::new().with_program(folder.join(program), |cmd| {
        assert_eq!(cmd.args[4], "--db");
        assert_eq!(Path::new(&cmd.args[5]), Path::new(FAKE_TOP).join("cargo-home/advisory-db"));
        Ok(Output { code: Some(0), stdout: include_bytes!("fixtures/clean.json").to_vec(), stderr: vec![] })
    });
    let rule = Rule::new("audit", Engine::CargoAudit, "vulnerability");
    for (name, vars, files, missing) in [
        ("no crates folder", vars.clone(), FakeFiles::new(), Some(db.display().to_string())),
        ("no home", EnvVars::default(), FakeFiles::new(), Some(HOME_VAR.to_string())),
        ("kind check", vars, FakeFiles::new().with_folder(db.join("crates")), None),
    ] {
        let ports = EnginePorts { vars: &vars, files: &files, processes: &processes, env: &env, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_cargo_audit(&CARGO_AUDIT, &rule, folder, host);
            assert_eq!(host.raw_chars.get().is_some(), missing.is_none(), "{name}: {result:?}");
            match (missing, result) {
                (Some(token), Err(Stop::NotAvailable { why })) => assert!(why.contains(&token), "{name}: {why}"),
                (None, Ok(hits)) => assert!(hits.is_empty(), "{name}: {hits:?}"),
                (_, other) => panic!("{name}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_cargo_audit_rejects_invalid_report() {
    let folder = Path::new(FAKE_TOP);
    let vars = EnvVars(vec![("CARGO_HOME".into(), folder.into())]);
    let files = FakeFiles::new().with_folder(folder.join("advisory-db/crates"));
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "cargo-audit.exe" } else { "cargo-audit" };
    let processes = FakeProcesses::new().with_program(folder.join(program), |_| {
        Ok(Output { code: Some(0), stdout: b"broken".to_vec(), stderr: vec![] })
    });
    let ports = EnginePorts { vars: &vars, files: &files, processes: &processes, env: &env, ..fake_ports() };
    check_host(ports, None, |host| {
        let rule = Rule::new("audit", Engine::CargoAudit, "vulnerability");
        let result = run_cargo_audit(&CARGO_AUDIT, &rule, folder, host);
        assert!(matches!(&result, Err(Stop::Failed { code: Some(0), stderr })
            if stderr.contains("JSON")), "{result:?}");
    });
}
