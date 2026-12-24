// codechi:test zut
use super::answered;
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, Output, PathEnv};
use ports_fakes::FakeProcesses;
use std::path::Path;

#[test]
fn answered_cases() {
    let top = Path::new(FAKE_TOP);
    let env = PathEnv { path: Some(top.into()), pathext: None };
    let swift = top.join(if cfg!(windows) { "swift.exe" } else { "swift" });
    for (program, code, stderr, expected) in [
        ("swift", Some(0), "warning", Ok(Output {
            code: Some(0), stdout: b"not JSON".to_vec(), stderr: b"warning".to_vec(),
        })),
        ("swift", Some(2), "error", Err(Stop::Failed { code: Some(2), stderr: "error".into() })),
        ("swift", Some(1), "", Err(Stop::Failed { code: Some(1), stderr: "not JSON".into() })),
        ("swift", None, "killed", Err(Stop::Failed { code: None, stderr: "killed".into() })),
        ("missing", None, "", Err(Stop::NotOnPath { program: "missing".into() })),
    ] {
        let processes = FakeProcesses::new().with_program(&swift, move |_| Ok(Output {
            code, stdout: b"not JSON".to_vec(), stderr: stderr.as_bytes().to_vec(),
        }));
        let ports = EnginePorts { processes: &processes, env: &env, ..fake_ports() };
        let result = check_host(ports, None, |host| answered(&Cmd::new(program), host));
        assert_eq!(result, expected, "{program} {code:?} {stderr:?}");
    }
}
