//! `refusal`: the error cctao gives for an entry on a path under the home folder that it will not write through.

use std::io;
use std::path::Path;

/// `<path> is not where cctao writes under HOME`, of kind `Other`: a link or the wrong kind of entry on the path.
pub(super) fn refusal(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::Other, format!("{} is not where cctao writes under HOME", path.display()))
}
