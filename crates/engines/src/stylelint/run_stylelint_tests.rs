// codechi:test zut
use super::{run_stylelint, STYLELINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_stylelint_stops_on_listing_error() {
    let folder = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(folder);
    let rule = Rule::new("css", Engine::Stylelint, "color-no-invalid-hex");
    for call in [RepoCall::TrackedEntries, RepoCall::UntrackedEntries] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Unavailable);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            assert_eq!(run_stylelint(&STYLELINT, &rule, folder, host), Err(Stop::NotOnPath { program: "git".into() }), "{call:?}");
        });
    }
}
