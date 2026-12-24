// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::repo_top::repo_top;
use crate::types::Stop;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::PathBuf;

#[test]
fn repo_top_resolution_failure() {
    let repo = fake_copy(&[]);
    let nested = PathBuf::from(FAKE_TOP).join("a/b");
    for (label, files, folder, expected) in [
        (
            "nested folder",
            FakeFiles::new().with_folder(&nested),
            nested,
            Ok(PathBuf::from(FAKE_TOP)),
        ),
        (
            "missing repository top",
            FakeFiles::new(),
            PathBuf::from(FAKE_TOP),
            Err(Stop::Failed {
                code: None,
                stderr: format!("cannot resolve the repository top {FAKE_TOP}: no such file or folder"),
            }),
        ),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(repo_top(&folder, ports), expected, "{label}");
    }
}
