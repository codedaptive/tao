// codechi:test zut
use super::{run_detekt, DETEKT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_detekt_config_layers() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Demo.kt"]);
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "detekt.exe" } else { "detekt" };
    for (config, expected) in [(None, "detekt.yml"), (Some("custom.yml"), "custom.yml")] {
        let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "").with_file(folder.join("detekt.yml"), "")
            .with_file(folder.join("custom.yml"), "");
        let processes = FakeProcesses::new().with_program(folder.join(program), move |cmd| {
            let args = cmd.args.windows(2).find(|pair| pair[0] == "--config").unwrap();
            let (first, layer) = args[1].to_str().unwrap().split_once(',').unwrap();
            assert_eq!(Path::new(first), folder.join(expected));
            assert!(!layer.is_empty());
            Ok(Output { code: Some(1), stdout: vec![], stderr: vec![] })
        });
        let mut rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
        rule.config = config.map(String::from);
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_detekt(&DETEKT, &rule, folder, host);
            assert!(host.raw_chars.get().is_some(), "{expected}: {result:?}");
        });
    }
}

#[test]
fn run_detekt_temp_failures() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Demo.kt"]);
    let rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
    for (call, token) in [(1, "config layer"), (2, "report file")] {
        let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "")
            .with_failing_call(FilesOp::MakeTempFile, call, FileError::Other("full".into()));
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_detekt(&DETEKT, &rule, folder, host);
            assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
                if stderr.contains(token) && stderr.contains("full")), "{token}: {result:?}");
        });
    }
}
