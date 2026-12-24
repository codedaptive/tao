// codechi:test zut
use super::{run_swift_package, SWIFT_PACKAGE};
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
fn swift_package_failures() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Package.swift"]);
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let processes = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "swift.exe" } else { "swift" }), |_| {
        Ok(Output { code: Some(0), stdout: b"bad-json".to_vec(), stderr: vec![] })
    });
    for (layers, failure, expected, token) in [
        (false, None, None, "layers"),
        (true, Some(FilesOp::MakeTempDir), None, "scratch"),
        (true, Some(FilesOp::ResolveFile), None, "Package.swift"),
        (true, None, Some(0), "bad-json"),
    ] {
        let mut rule = Rule::new("r", Engine::SwiftPackage, "layers");
        if layers {
            rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
        }
        let files = FakeFiles::new().with_file(top.join("Package.swift"), "");
        let files = match failure {
            Some(op) => files.with_failing_call(op, 1, FileError::NotFound),
            None => files,
        };
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        let got = check_host(ports, None, |host| run_swift_package(&SWIFT_PACKAGE, &rule, top, host));
        assert!(matches!(&got, Err(Stop::Failed { code, stderr }) if *code == expected && stderr.contains(token)), "{token}: {got:?}");
    }
}

#[test]
fn swift_package_keeps_unresolved_dependency_paths() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["low/Package.swift"]);
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let mut rule = Rule::new("r", Engine::SwiftPackage, "layers");
    rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
    let stdout = serde_json::json!({"dependencies":[{"fileSystem":[{"path":top.join("high/alias")}]}]});
    let processes = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "swift.exe" } else { "swift" }), move |_| {
        Ok(Output { code: Some(0), stdout: stdout.to_string().into_bytes(), stderr: vec![] })
    });
    for (fail, what) in [
        (false, "low (layer low) depends on high/real (layer high), a higher layer"),
        (true, "low (layer low) depends on high/alias (layer high), a higher layer"),
    ] {
        let files = FakeFiles::new().with_file(top.join("low/Package.swift"), "")
            .with_folder(top.join("high/real")).with_link(top.join("high/alias"), "real");
        let files = if fail { files.with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound) } else { files };
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        let got = check_host(ports, None, |host| run_swift_package(&SWIFT_PACKAGE, &rule, top, host));
        assert_eq!(got, Ok(vec![Hit {
            path: RelPath::new("low/Package.swift"), line: None, col: None, what: what.into(),
        }]), "failed resolution: {fail}");
    }
}
