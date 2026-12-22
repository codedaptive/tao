// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::change_adds_of;
use rules::RelPath;

#[test]
fn change_adds_of_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["new"]);
    let files = FakeFiles::new().with_file(top.join("new"), b"one\r\ntwo");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(change_adds_of(top, "HEAD", &|_| true, ports), Ok(vec![
        (RelPath::new("new"), vec![(1, "one".into()), (2, "two".into())]),
    ]));
}
