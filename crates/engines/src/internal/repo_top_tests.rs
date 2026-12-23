// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use std::path::Path;
use crate::repo_top::repo_top;
use crate::types::Stop;

#[test]
fn repo_top_resolution_failure() {
    let repo = fake_copy(&[]);
    let ports = EnginePorts { repo: &repo, ..fake_ports() };
    assert_eq!(repo_top(Path::new(FAKE_TOP), ports), Err(Stop::Failed {
        code: None, stderr: format!("cannot resolve the repository top {FAKE_TOP}: no such file or folder"),
    }));
}
