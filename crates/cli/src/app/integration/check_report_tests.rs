// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::read_history_tests::id;
use crate::app::{check_report::check_report, CheckWorld};
use report::{ApprovalCheck, ReportError};
use rules::RuleFile;
use std::path::Path;

#[test]
fn conditions_compared_error() {
    let top = Path::new("repo");
    let world = CheckWorld {
        build_report_compared: &|_, _, (folder, oid), _, _, _| {
            assert_eq!((folder, oid), (top, &id("a")));
            Err(ReportError::Folder { folder: folder.into(), why: "outside".into() })
        },
        ..CheckWorld::real(real_ports(), None, real_report_ports())
    };
    let result = check_report(&world, &RuleFile::new(top.into()), (top, &[]), Some((top, &id("a"))), false,
        vec![], &ApprovalCheck::default(), &mut std::io::sink());
    assert!(matches!(result, Err(ReportError::Folder { folder, why }) if folder == top && why == "outside"));
}
