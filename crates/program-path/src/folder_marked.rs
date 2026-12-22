use std::path::{Path, is_separator};

pub fn folder_marked(path: &Path) -> bool {
    let bytes = path.as_os_str().as_encoded_bytes();
    bytes.strip_suffix(b".").unwrap_or(bytes).last().is_some_and(|&b| is_separator(char::from(b)))
}
