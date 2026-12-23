// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::link_head_entries::link_head_entries;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::RepoCall;
use std::path::Path;

#[test]
fn pin_lookup_stops_before_linking() {
    let repo = fake_copy(&[]).with_failure(RepoCall::NestedRepositoryPins, RepoError::Stopped {
        message: "pins interrupted".into(),
    });
    let mut links = vec![];
    let ports = EnginePorts { repo: &repo, ..fake_ports() };
    assert_eq!(link_head_entries(Path::new(FAKE_TOP), Path::new("copy"), &mut links, ports),
        Err(Stop::Failed { code: None, stderr: "pins interrupted".into() }));
    assert!(links.is_empty());
}
