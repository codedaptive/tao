// codechi:test zut
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::ignored_python;
use ports::Oid;
use ports_fakes::FakeRepo;

#[test]
fn ignored_python_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = FakeRepo::new().with_copy(top.into(), Oid("head".into()), vec![], vec![],
        vec!["env/".into(), "empty/".into(), "notes".into()], vec![]);
    let files = FakeFiles::new().with_file(top.join("env/lib/a.py"), b"")
        .with_link(top.join("empty/redirect"), "../env");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(ignored_python(top, ports), Ok(vec![(top.join("env"), true)]));
}
