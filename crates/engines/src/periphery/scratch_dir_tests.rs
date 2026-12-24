// codechi:test zut
use super::ScratchDir;
use crate::fake_top::FAKE_TOP;
use ports::{FileKind, Files};
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn creates_periphery_folder() {
    let files = FakeFiles::new();
    let scratch = ScratchDir::new(&files).unwrap();
    let folder = Path::new(FAKE_TOP).ancestors().last().unwrap().join("fake-temp/cctao-periphery-0");
    assert_eq!(scratch.path, folder);
    assert_eq!(files.read_info(&folder).unwrap().kind, FileKind::Folder);
}

#[test]
fn scratch_creation_reports_failure() {
    let files = FakeFiles::new().with_failing_call(ports_fakes::FilesOp::MakeTempDir, 1, ports::FileError::Exists);
    assert!(matches!(ScratchDir::new(&files), Err(ports::FileError::Exists)));
}
