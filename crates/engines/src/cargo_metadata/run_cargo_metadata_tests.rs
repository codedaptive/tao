// codechi:test zut
use super::{run_cargo_metadata, CARGO_METADATA};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::{Hit, Stop};
use crate::EnginePorts;
use ports::{FileError, Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses, FilesOp};
use rules::{Engine, RelPath, Rule};
use std::path::Path;

#[test]
fn cargo_metadata_failures() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Cargo.toml"]);
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let cargo = top.join(if cfg!(windows) { "cargo.exe" } else { "cargo" });
    for (layers, unreadable, exit, expected, token) in [
        (false, false, 0, None, "layers"),
        (true, true, 0, None, "Cargo.toml"),
        (true, false, 101, Some(101), "metadata failed"),
        (true, false, 0, Some(0), "bad-json"),
    ] {
        let mut rule = Rule::new("r", Engine::CargoMetadata, "layers");
        if layers {
            rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
        }
        let files = FakeFiles::new().with_file(top.join("Cargo.toml"), "");
        let files = if unreadable { files.with_failing_call(FilesOp::ResolveFile, 1, FileError::NotFound) } else { files };
        let processes = FakeProcesses::new().with_program(&cargo, move |_| Ok(Output {
            code: Some(exit), stdout: b"bad-json".to_vec(),
            stderr: if exit == 0 { vec![] } else { b"metadata failed".to_vec() },
        }));
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        let got = check_host(ports, None, |host| run_cargo_metadata(&CARGO_METADATA, &rule, top, host));
        assert!(matches!(&got, Err(Stop::Failed { code, stderr }) if *code == expected && stderr.contains(token)), "{token}: {got:?}");
    }
}

#[test]
fn cargo_metadata_keeps_unresolved_package_paths() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Cargo.toml"]);
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let mut rule = Rule::new("r", Engine::CargoMetadata, "layers");
    rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
    let stdout = serde_json::json!({"workspace_default_members": [], "packages": [{
        "name": "a", "id": "a", "manifest_path": top.join("low/alias/Cargo.toml"),
        "dependencies": [{"path": top.join("high/alias")}]
    }]});
    let processes = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "cargo.exe" } else { "cargo" }), move |_| {
        Ok(Output { code: Some(0), stdout: stdout.to_string().into_bytes(), stderr: vec![] })
    });
    for (op, path, what) in [
        (FilesOp::ResolveFile, "low/alias/Cargo.toml", "low/alias (layer low) depends on high/real (layer high), a higher layer"),
        (FilesOp::ResolveDir, "low/real/Cargo.toml", "low/real (layer low) depends on high/alias (layer high), a higher layer"),
    ] {
        let files = FakeFiles::new().with_file(top.join("Cargo.toml"), "")
            .with_file(top.join("low/real/Cargo.toml"), "").with_folder(top.join("high/real"))
            .with_link(top.join("low/alias"), "real").with_link(top.join("high/alias"), "real")
            .with_failing_call(op, 2, FileError::NotFound);
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        let got = check_host(ports, None, |host| run_cargo_metadata(&CARGO_METADATA, &rule, top, host));
        assert_eq!(got, Ok(vec![Hit { path: RelPath::new(path), line: None, col: None, what: what.into() }]), "{op:?}");
    }
}

#[test]
fn cargo_metadata_uses_the_first_workspace_record_once() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Cargo.toml", "low/Cargo.toml"]);
    let files = FakeFiles::new().with_file(top.join("Cargo.toml"), "").with_file(top.join("low/Cargo.toml"), "");
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let mut rule = Rule::new("r", Engine::CargoMetadata, "layers");
    rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
    let stdout = serde_json::json!({"workspace_default_members": [], "packages": [
        {"name":"a", "id":"a", "manifest_path":top.join("low/Cargo.toml"), "dependencies":[]},
        {"name":"a", "id":"a", "manifest_path":top.join("low/Cargo.toml"), "dependencies":[{"path":top.join("high")} ]}
    ]});
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = calls.clone();
    let processes = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "cargo.exe" } else { "cargo" }), move |_| {
        seen.set(seen.get() + 1);
        Ok(Output { code: Some(0), stdout: stdout.to_string().into_bytes(), stderr: vec![] })
    });
    let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
    assert_eq!(check_host(ports, None, |host| run_cargo_metadata(&CARGO_METADATA, &rule, top, host)), Ok(vec![]));
    assert_eq!(calls.get(), 1);
}
