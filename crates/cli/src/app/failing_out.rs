use std::io::{self, Write};

pub(crate) struct FailingOut {
    pub(crate) limit: usize,
    pub(crate) written: Vec<u8>,
}

impl FailingOut {
    pub(crate) fn after(limit: usize) -> Self {
        Self { limit, written: Vec::new() }
    }
}

impl Write for FailingOut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let remaining = self.limit.saturating_sub(self.written.len());
        if remaining == 0 {
            return Err(io::Error::other("disk full"));
        }
        let count = remaining.min(buf.len());
        self.written.extend_from_slice(&buf[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
