// codechi:test zut
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::rule_availability_in::rule_availability_in;
use crate::types::Availability;
use crate::EnginePorts;
use ports::{Output, PathEnv};
use ports_fakes::FakeProcesses;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn rule_availability_in_cases() {
    let folder = Path::new(FAKE_TOP);
    let env = PathEnv { path: Some(folder.into()), pathext: Some(".EXE".into()) };
    let git = folder.join(if cfg!(windows) { "git.exe" } else { "git" });
    let processes = FakeProcesses::new().with_program(git, |_| {
        Ok(Output { code: Some(0), stdout: b"git version 2.45.0\n".to_vec(), stderr: vec![] })
    });
    let ports = EnginePorts { processes: &processes, env: &env, ..fake_ports() };
    for (label, rule, why) in [
        ("no adapter", Rule::new("slop", Engine::Tessera, "slop"), "no adapter for ting in this build"),
        ("Git without ripgrep", Rule::new("refs", Engine::Git, "line_refs"), "rg not found on PATH"),
    ] {
        assert_eq!(rule_availability_in(&rule, folder, ports), Availability::NotAvailable { why: why.into() }, "{label}");
    }
}
