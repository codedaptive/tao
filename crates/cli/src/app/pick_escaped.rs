use super::escaped_writer::EscapedWriter;
use crate::Harness;
use std::io::{self, BufRead, Write};

pub(crate) fn pick_escaped(
    detected: &[Harness],
    input: &mut dyn BufRead,
    err: &mut dyn Write,
) -> io::Result<Vec<Harness>> {
    crate::install::pick_harnesses(detected, input, &mut EscapedWriter { inner: err })
}
