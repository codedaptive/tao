// codechi:test zut
use super::cannot_write_report::cannot_write_report;
use super::failing_out::FailingOut;
use std::io;

#[test]
fn cannot_write_report_rows() {
    let error = io::Error::other("disk full");
    let mut err = Vec::new();
    assert_eq!(cannot_write_report(&error, &mut err), 2);
    assert_eq!(err, b"cctao: cannot write the report: disk full\n");

    let mut err = FailingOut::after(0);
    assert_eq!(cannot_write_report(&error, &mut err), 2);
    assert!(err.written.is_empty());
}
