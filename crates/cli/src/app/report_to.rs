use super::cannot_write_report::cannot_write_report;
use std::io::{self, Write};

struct ReportWriter<'a> {
    inner: &'a mut dyn Write,
    failure: Option<io::Error>,
    flushed: bool,
}

impl ReportWriter<'_> {
    fn forward(&mut self, action: impl FnOnce(&mut dyn Write) -> io::Result<()>) -> io::Result<()> {
        if let Some(error) = &self.failure {
            return Err(io::Error::new(error.kind(), error.to_string()));
        }
        action(self.inner).inspect_err(|error| {
            self.failure = Some(io::Error::new(error.kind(), error.to_string()));
        })
    }
}

impl Write for ReportWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_all(buf)?;
        Ok(buf.len())
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.flushed = false;
        self.forward(|inner| inner.write_all(buf))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.forward(|inner| inner.flush())?;
        self.flushed = true;
        Ok(())
    }
}

pub(crate) fn report_to(
    out: &mut dyn Write,
    err: &mut dyn Write,
    body: impl FnOnce(&mut dyn Write, &mut dyn Write) -> u8,
) -> u8 {
    let mut guarded = ReportWriter { inner: out, failure: None, flushed: false };
    let code = body(&mut guarded, err);
    if !guarded.flushed {
        let _ = guarded.flush();
    }
    if let Some(error) = guarded.failure {
        return cannot_write_report(&error, err);
    }
    code
}
