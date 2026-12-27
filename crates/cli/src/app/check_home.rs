use super::escaped_writer::EscapedWriter;
use crate::Home;
use engines::HOME_VAR;
use std::io::Write;
use std::path::PathBuf;

pub(crate) fn check_home(home: Home, err: &mut dyn Write) -> Option<PathBuf> {
    match home {
        Home::Unset => None,
        Home::Absolute(path) => Some(path),
        Home::NotAbsolute(path) => {
            let _ = writeln!(
                EscapedWriter { inner: err },
                "cctao: {HOME_VAR} is not absolute ({}), so nothing is kept for this run",
                path.display()
            );
            None
        }
    }
}
