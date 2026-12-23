// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::app::{approval_check_of::approval_check_of, BaseError, CheckWorld};
use report::{ApprovalCheck, Oid};
use rules::RuleFile;

#[test]
fn real_approval_errors() {
    let home = Home::new();
    let rf = RuleFile::new(home.0.clone());
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let oid = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let path = home.0.join("missing/tao.toml");
    assert_eq!(approval_check_of(None, &path, &rf, None, &world), Ok(ApprovalCheck::default()), "no policy");
    for (rev, token) in [(None, "''"), (Some("old"), "'old'")] {
        let Err(BaseError::Usage(error)) = approval_check_of(rev, &path, &rf, Some(&oid), &world) else { panic!("{token}") };
        assert!(error.what.contains(token), "{token}");
    }
}

#[cfg(unix)]
#[test]
fn invalid_rule_names() {
    use crate::app::{read_base_rule_file::read_base_rule_file, RulesWorld};
    use std::os::unix::ffi::OsStrExt;
    let home = Home::new();
    let path = home.0.join(std::ffi::OsStr::from_bytes(b"\xff"));
    let rf = RuleFile::new(home.0.clone());
    let oid = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let check = (CheckWorld::real(real_ports(), None, real_report_ports()).approvals)(&path, &rf, &oid, "main").err();
    let rules = read_base_rule_file(&path, "main", &RulesWorld::real(real_ports(), real_clock())).err();
    for (flag, error) in [("--base", check), ("--loosened", rules)] {
        let Some(BaseError::Usage(error)) = error else { panic!("{flag}") };
        assert!(error.what.contains("UTF-8") && error.fix.contains(flag), "{flag}");
    }
}
