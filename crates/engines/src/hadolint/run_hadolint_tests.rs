// codechi:test zut
use super::{run_hadolint, HADOLINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::{EnginePorts, EnvVars};
use ports::{Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses};
use rules::{Engine, Rule};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn run_hadolint_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join(".hadolint.yaml");
    let repo = fake_copy(&["Dockerfile"]);
    let files = FakeFiles::new().with_file(folder.join("Dockerfile"), "FROM alpine").with_file(&config, "")
        .with_failing_call(ports_fakes::FilesOp::ReadInfo, 1, ports::FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("docker", Engine::Hadolint, "DL3006");
        let got = run_hadolint(&HADOLINT, &rule, folder, &crate::host::Host { run: &run, on_path: &|_| true, ..*host });
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()
        ) }));
        assert!(!ran.get());
    });
}

#[test]
fn run_hadolint_uses_the_supplied_variables_and_config() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Dockerfile"]);
    let vars = EnvVars(vec![
        ("HADOLINT_IGNORE".into(), "DL3006".into()),
        ("OTHER".into(), "keep".into()),
        ("HADOLINT_CUSTOM".into(), "on".into()),
    ]);
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "hadolint.exe" } else { "hadolint" };
    let processes = FakeProcesses::new().with_program(folder.join(program), |cmd| {
        assert_eq!(cmd.env_remove, ["HADOLINT_IGNORE", "HADOLINT_CUSTOM"].map(OsString::from));
        Ok(Output { code: Some(0), stdout: include_bytes!("fixtures/clean.sarif").to_vec(), stderr: vec![] })
    });
    for (config, text, ignored) in [
        (None, "{}\n", false),
        (None, "ignored: [DL3006]\n", true),
        (Some("own.yaml"), "ignored: [DL3006]\n", true),
    ] {
        let mut rule = Rule::new("docker", Engine::Hadolint, "DL3006");
        rule.config = config.map(String::from);
        let name = config.unwrap_or(".hadolint.yaml");
        let files = FakeFiles::new().with_file(folder.join("Dockerfile"), "FROM alpine\n").with_file(folder.join(name), text);
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, vars: &vars, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_hadolint(&HADOLINT, &rule, folder, host);
            assert_eq!(host.raw_chars.get().is_none(), ignored, "{name} {text}: {result:?}");
            match (ignored, result) {
                (false, Ok(hits)) => assert!(hits.is_empty(), "{name}: {hits:?}"),
                (true, Err(Stop::Failed { code: None, stderr })) => {
                    assert!(stderr.contains(name) && stderr.contains("ignored"), "{name}: {stderr}");
                }
                (_, other) => panic!("{name} {text}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_hadolint_stops_before_launch() {
    use crate::host::Host;
    use ports::FileError;
    use ports_fakes::FilesOp;
    use rules::RelPath;

    let folder = Path::new(FAKE_TOP);
    for (case, only, config) in [
        ("empty", vec![], None),
        ("outside", vec![RelPath::new("docs")], None),
        ("write", vec![], None),
        ("read", vec![], Some("missing.yaml")),
    ] {
        let repo = if case == "empty" { fake_copy(&[]) } else { fake_copy(&["Dockerfile"]) };
        let files = FakeFiles::new().with_file(folder.join("Dockerfile"), "FROM alpine")
            .with_failing_call(FilesOp::MakeTempFile, 1, FileError::Other("full".into()));
        let mut rule = Rule::new("docker", Engine::Hadolint, "DL3006");
        rule.config = config.map(String::from);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_hadolint(&HADOLINT, &rule, folder, &Host { only: &only, ..*host });
            match (case, result) {
                ("empty", Err(Stop::NoFiles { why })) => assert!(why.contains("engine")),
                ("outside", Err(Stop::NoFiles { why })) => assert!(why.contains("paths")),
                ("write", Err(Stop::Failed { code: None, stderr })) => assert!(stderr.contains("full")),
                ("read", Err(Stop::Failed { code: None, stderr })) => assert!(stderr.contains("missing.yaml")),
                (_, other) => panic!("{case}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_hadolint_batches_in_order() {
    let folder = Path::new(FAKE_TOP);
    let long = "a".repeat(17_000);
    let names = [format!("{long}1.Dockerfile"), format!("{long}2.Dockerfile")];
    let repo = crate::fake_copy::fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(folder.join(&names[0]), "").with_file(folder.join(&names[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let calls = std::cell::Cell::new(0);
        let run = |cmd: &ports::Cmd| {
            let path = &names[calls.get()];
            assert!(cmd.args.ends_with(&["--".into(), path.as_str().into()]), "two 17,000-character names exceed 32,767");
            calls.set(calls.get() + 1);
            let stdout = serde_json::json!({"runs": [{"results": [{
                "ruleId": "DL3006", "locations": [{"physicalLocation": {"artifactLocation": {"uri": path}}}]
            }]}]}).to_string().into_bytes();
            Ok(ports::Output { code: Some(1), stdout, stderr: vec![] })
        };
        let rule = Rule::new("r", Engine::Hadolint, "DL3006");
        let hits = run_hadolint(&HADOLINT, &rule, folder, &crate::host::Host { run: &run, ..*host }).unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), names.each_ref().map(String::as_str));
    });
}
