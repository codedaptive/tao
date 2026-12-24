use super::escape_controls::escape_controls;
use super::escaped_writer::EscapedWriter;
use std::io::{self, Write};

impl Write for EscapedWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_all(buf)?;
        Ok(buf.len())
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.inner.write_all(escape_controls(&String::from_utf8_lossy(buf)).as_bytes())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
