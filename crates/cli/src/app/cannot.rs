use std::io::Write;

pub(super) fn cannot(verb: &str, what: &str, next: &str, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "cctao: cannot {verb}: {what}\nnext: {next}");
    1
}
