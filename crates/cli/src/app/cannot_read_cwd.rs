use super::escaped_writer::EscapedWriter;
use std::io::Write;

pub fn cannot_read_cwd(error: &std::io::Error, err: &mut dyn Write) {
    let _ = writeln!(
        EscapedWriter { inner: err },
        "cctao: cannot read the current directory: {error}\nnext: run cctao from a folder that exists"
    );
}
