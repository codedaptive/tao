// codechi:test zut
use crate::group_threshold::group_threshold;
use rules::RuleFile;
use std::path::Path;

#[test]
fn a_bad_pending_threshold_gives_no_group_config() {
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'clippy'\ncheck = 'clippy::excessive_nesting'\nparams = { max_nesting = 0 }\nfix = 'f'\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    assert!(group_threshold(&[&file.rules[0]], &[0], Ok(Path::new(".")), crate::fake_ports::fake_ports().files).is_none());
}
