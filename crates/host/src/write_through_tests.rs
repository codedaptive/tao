// codechi:test zut
use crate::write_through::write_through;
use ports::FileError;
use std::io::{self, Write};

struct LimitedWriter {
    written: Vec<u8>,
    capacity: usize,
}

impl Write for LimitedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let remaining = self.capacity - self.written.len();
        if remaining == 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "disk full"));
        }
        let accepted = remaining.min(buf.len());
        self.written.extend_from_slice(&buf[..accepted]);
        Ok(accepted)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn write_through_leaves_the_accepted_prefix() {
    for (name, capacity, expected, written) in [
        ("zero", 0, Err(FileError::Other("disk full".into())), &b""[..]),
        ("prefix", 3, Err(FileError::Other("disk full".into())), &b"hel"[..]),
        ("exact", 5, Ok(()), &b"hello"[..]),
        ("spare", 9, Ok(()), &b"hello"[..]),
    ] {
        let mut writer = LimitedWriter { written: Vec::new(), capacity };
        assert_eq!(write_through(&mut writer, b"hello"), expected, "{name}");
        assert_eq!(writer.written, written, "{name}");
    }
}
