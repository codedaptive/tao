// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::script_paths::script_paths;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use std::path::Path;

#[test]
fn failed_script_listing_does_not_claim_no_files() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(top);
    for (repo, expected) in [
        (fake_copy(&[]), Ok(vec![])),
        (fake_copy(&[]).with_failure(RepoCall::UntrackedEntries, RepoError::Unavailable),
            Err(crate::types::Stop::NotOnPath { program: "git".into() })),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(script_paths(top, ports), expected);
    }
}
