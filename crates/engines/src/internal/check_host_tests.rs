// codechi:test zut
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::EnginePorts;
use ports::{Cmd, Output, PathEnv};
use ports_fakes::FakeProcesses;
use std::path::Path;

#[test]
fn check_host_uses_supplied_processes_and_environment() {
    let bin = Path::new(if cfg!(windows) { r"C:\tools" } else { "/tools" });
    let env = PathEnv { path: Some(bin.into()), pathext: None };
    let processes = FakeProcesses::new()
        .with_file(bin.join("plain.exe"))
        .with_program(bin.join("probe.exe"), |cmd| {
            assert_eq!(cmd.stdin, b"payload");
            Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
        });
    let ports = EnginePorts { processes: &processes, env: &env, ..fake_ports() };
    for base in [Some("abc123"), None] {
        check_host(ports, base, |host| {
            assert_eq!(host.base, base);
            assert!(host.only.is_empty());
            assert_eq!(host.raw_chars.replace(Some(7)), None);
            assert!(host.skipped.take().is_empty());
            assert!((host.on_path)("probe.exe"));
            assert!(!(host.on_path)("plain.exe"));
            assert!(!(host.on_path)("absent.exe"));
            let mut cmd = Cmd::new("probe.exe");
            cmd.stdin = b"payload".to_vec();
            (host.run)(&cmd).unwrap();
        });
    }
}
