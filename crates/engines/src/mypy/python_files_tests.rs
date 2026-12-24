// codechi:test zut
use super::python_files;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use std::path::{Path, PathBuf};

#[test]
fn python_files_selects_sources_or_reports_listing_failure() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_file(top.join("a.pyi"), "").with_file(top.join("notes.txt"), "");
    for (label, repo, expected) in [
        ("stub", fake_copy(&["a.pyi", "notes.txt"]), Ok(vec![PathBuf::from("a.pyi")])),
        ("no Python", fake_copy(&["notes.txt"]), Ok(vec![])),
        (
            "listing failure",
            fake_copy(&["a.pyi"]).with_failure(RepoCall::TrackedEntries, RepoError::Failed {
                message: "bad index".into(), exit_status: Some(128),
            }),
            Err(Stop::Failed { code: Some(128), stderr: "bad index".into() }),
        ),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(python_files(top, ports), expected, "{label}");
    }
}
