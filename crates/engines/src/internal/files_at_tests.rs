// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::files_at::files_at;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use rules::RelPath;
use std::path::Path;

#[test]
fn files_at_cases() {
    let top = Path::new(FAKE_TOP);
    let folder = top.join("pkg");
    let files = FakeFiles::new().with_folder(top).with_folder(&folder)
        .with_file(folder.join("file"), b"").with_folder(folder.join("dir"));
    for (path, expected) in [
        ("pkg/file", vec![RelPath::new("file")]),
        ("pkg/dir", vec![]),
        ("pkg/missing", vec![]),
    ] {
        let repo = fake_copy(&[path]);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(files_at(top, &folder, ports), Ok(expected), "{path}");
    }
}
