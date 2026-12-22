// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use crate::source_files::source_files;
use crate::types::Stop;
use ports::RepoError;
use ports_fakes::RepoCall;

#[test]
fn source_files_listing_errors() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(top);
    for call in [RepoCall::TrackedEntries, RepoCall::UntrackedEntries] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Failed { message: "bad index".into(), exit_status: Some(128) });
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(source_files(top, |_| true, ports), Err(Stop::Failed { code: Some(128), stderr: "bad index".into() }), "{call:?}");
    }
}
