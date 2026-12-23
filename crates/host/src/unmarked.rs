use std::path::{Path, PathBuf};

pub(crate) fn unmarked(path: &Path) -> PathBuf {
    if !program_path::folder_marked(path) {
        return path.to_path_buf();
    }
    strip_markers(path)
}

#[cfg(unix)]
fn strip_markers(path: &Path) -> PathBuf {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    PathBuf::from(OsStr::from_bytes(&strip_units(path.as_os_str().as_bytes(), 0)))
}

#[cfg(windows)]
fn strip_markers(path: &Path) -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::Component;

    let prefix_len = match path.components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().encode_wide().count(),
        _ => 0,
    };
    let units: Vec<_> = path.as_os_str().encode_wide().collect();
    PathBuf::from(OsString::from_wide(&strip_units(&units, prefix_len)))
}

fn strip_units<T: Copy + Eq + From<u8>>(units: &[T], prefix_len: usize) -> Vec<T> {
    let separator = |&c: &T| c == T::from(b'/') || (cfg!(windows) && c == T::from(b'\\'));
    let (prefix, body) = units.split_at(prefix_len);
    let mut result = Vec::with_capacity(units.len());
    result.extend_from_slice(prefix);
    for (index, part) in body.split_inclusive(separator).enumerate() {
        let name = match part {
            [name @ .., last] if separator(last) => name,
            _ => part,
        };
        if index == 0 || name != [T::from(b'.')] {
            result.extend_from_slice(part);
        }
    }
    while result.len() > prefix_len + 1 && result.last().is_some_and(separator) {
        result.pop();
    }
    result
}
