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
