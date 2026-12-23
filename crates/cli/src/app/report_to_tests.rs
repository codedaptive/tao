// codechi:test zut
use super::failing_out::FailingOut;
use super::report_to::report_to;
use std::io::{self, Write};

struct SpecialOut {
    zero: bool,
    fail_flush: bool,
    calls: usize,
    written: Vec<u8>,
}

impl Write for SpecialOut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        if self.zero {
            Ok(0)
        } else {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.fail_flush { Err(io::Error::other("disk full")) } else { Ok(()) }
    }
}

#[test]
fn report_to_reports_the_first_output_failure() {
    for (case, limit, body_code, expected_code, expected_out, expected_err) in [
        ("success", 6, 1, 1, &b"hello\n"[..], ""),
        ("short", 3, 0, 2, &b"hel"[..], "cctao: cannot write the report: disk full\n"),
        ("already error", 0, 2, 2, &b""[..], "cctao: cannot write the report: disk full\n"),
    ] {
        let mut out = FailingOut::after(limit);
        let mut err = Vec::new();
        let code = report_to(&mut out, &mut err, |out, _| {
            let _ = out.write_all(b"hello\n");
            body_code
        });
        assert_eq!(code, expected_code, "{case}");
        assert_eq!(out.written, expected_out, "{case}");
        assert_eq!(err, expected_err.as_bytes(), "{case}");
    }
    let mut out = FailingOut::after(0);
    let mut err = FailingOut::after(0);
    let code = report_to(&mut out, &mut err, |out, _| {
        let _ = out.write_all(b"hello\n");
        1
    });
    assert_eq!(code, 2, "stdout and stderr fail");
    assert!(out.written.is_empty());
    assert!(err.written.is_empty());

    for (case, zero, fail_flush, expected) in [
        ("write zero", true, false, "cctao: cannot write the report: failed to write whole buffer\n"),
        ("flush", false, true, "cctao: cannot write the report: disk full\n"),
    ] {
        let mut out = SpecialOut { zero, fail_flush, calls: 0, written: Vec::new() };
        let mut err = Vec::new();
        let code = report_to(&mut out, &mut err, |out, _| {
            let _ = out.write_all(b"hello\n");
            if zero {
                let _ = out.write_all(b"later");
            }
            0
        });
        assert_eq!(code, 2, "{case}");
        assert_eq!(err, expected.as_bytes(), "{case}");
        assert_eq!(out.calls, 1, "{case}");
        assert_eq!(out.written, if zero { &b""[..] } else { &b"hello\n"[..] }, "{case}");
    }
}
