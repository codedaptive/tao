use std::io::{self, Write};

pub(crate) fn cannot_write_report(error: &io::Error, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "cctao: cannot write the report: {error}");
    2
}
