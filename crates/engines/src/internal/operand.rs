//! `operand`: a path as an engine argument that no engine reads as an option.

use std::ffi::OsString;
use std::path::Path;

/// `path` as an operand. A relative path becomes `./<path>` (its bytes as they are, so a non-UTF-8 path survives): a
/// repository name starting with `-` (`--fix`, `-x.py`, `--config=evil`) would otherwise be read as an engine option.
/// `./` rather than `--`, since pylint does not honour `--`. An absolute path, and `.` (the folder itself, which keeps a
/// whole run's arguments as they were), never start with `-` and are returned as they are.
pub(crate) fn operand(path: &Path) -> OsString {
    if path.is_absolute() || path == Path::new(".") {
        return path.as_os_str().to_owned();
    }
    let mut operand = OsString::from("./");
    operand.push(path);
    operand
}
