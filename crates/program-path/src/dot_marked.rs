use std::path::{Path, is_separator};

pub fn dot_marked(path: &Path) -> bool {
    let mut bytes = path.as_os_str().as_encoded_bytes().iter().rev().copied();
    bytes.find(|&b| !is_separator(char::from(b))) == Some(b'.')
        && bytes.next().is_some_and(|b| is_separator(char::from(b)))
}
