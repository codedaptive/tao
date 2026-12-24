// codechi:test zit
use super::real_ports::real_ports;
use super::super::version_at::version_at;
use rules::Engine;
use std::path::PathBuf;

#[test]
fn version_at_rows() {
    let bin = std::env::temp_dir().join("cctao-version-at-fake-bin");
    let executable = bin.join(if cfg!(windows) { "ruff.exe" } else { "ruff" });
    let processes = ports_fakes::FakeProcesses::new().with_program(executable, |_| {
        Ok(ports::Output { code: Some(0), stdout: b"ruff 0.17.4\n".to_vec(), stderr: vec![] })
    });
    let env = ports::PathEnv { path: Some(bin.into_os_string()), pathext: Some(".EXE".into()) };
    let memo = engines::ProbeMemo::default();
    let ports = engines::EnginePorts { processes: &processes, env: &env, memo: &memo, ..real_ports() };
    let missing = std::env::temp_dir().join(format!("cctao-version-at-missing-{}", std::process::id()));
    assert_eq!(engines::version_in(Engine::Ruff, &missing, ports).as_deref(), Some("0.17.4"));
    let cases = [
        ("Tessera on an existing folder", Engine::Tessera, PathBuf::from(env!("CARGO_MANIFEST_DIR")), None),
        ("engine on a missing folder", Engine::Ruff, missing, None),
    ];
    for (name, engine, folder, expected) in cases {
        assert_eq!(version_at(engine, &folder, ports), expected, "{name}");
    }
}
