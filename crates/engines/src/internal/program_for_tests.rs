// codechi:test zut
use crate::eslint::ESLINT;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::program_for::program_for;
use crate::EnginePorts;
use ports_fakes::FakeProcesses;
use std::path::{Path, PathBuf};

#[test]
fn program_for_cases() {
    let top = Path::new(FAKE_TOP);
    let bin = top.join("node_modules").join(".bin");
    let local = bin.join(if cfg!(windows) { "eslint.CMD" } else { "eslint" });
    for (processes, expected) in [
        (FakeProcesses::new().with_file(bin.join("eslint")), PathBuf::from("eslint")),
        (FakeProcesses::new().with_program(&local, |_| unreachable!()), local),
    ] {
        let ports = EnginePorts { processes: &processes, ..fake_ports() };
        assert_eq!(program_for(&ESLINT, Some(top), ports), expected.as_os_str());
    }
}
