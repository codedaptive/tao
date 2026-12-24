// codechi:test zut
use super::{run_eslint, ESLINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_eslint_stops_on_listing_failure() {
    let folder = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(folder);
    let rule = Rule::new("vars", Engine::Eslint, "no-var");
    for call in [RepoCall::TrackedEntries, RepoCall::UntrackedEntries] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Failed {
            message: "index unreadable".into(), exit_status: Some(128),
        });
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let host = Host { run: &|_| panic!("launched after {call:?} failed"), ..*host };
            assert_eq!(run_eslint(&ESLINT, &rule, folder, &host),
                Err(Stop::Failed { code: Some(128), stderr: "index unreadable".into() }), "{call:?}");
            assert_eq!(host.raw_chars.get(), None, "{call:?}");
        });
    }
}
