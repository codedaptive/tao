// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::co_change_of;
use rules::RelPath;

#[test]
fn co_change_of_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["new"]);
    for (bytes, line) in [(b"one".as_slice(), Some(1)), (b"", None), (b"a\0b", None)] {
        let files = FakeFiles::new().with_file(top.join("new"), bytes);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(co_change_of(top, "HEAD", &|_| true, ports), Ok(vec![(RelPath::new("new"), line)]));
    }
}
