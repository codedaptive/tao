// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::shell_files;

#[test]
fn shell_files_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["run", "skip.sh", "missing.sh"]);
    let files = FakeFiles::new().with_file(top.join("run"), b"#!/bin/sh\n")
        .with_file(top.join("skip.sh"), b"#!/bin/python\n");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(shell_files(top, ports), Ok(vec![std::path::PathBuf::from("run")]));
}
