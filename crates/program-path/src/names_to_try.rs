use std::ffi::{OsStr, OsString};

const DEFAULT_PATHEXT: [&str; 4] = [".COM", ".EXE", ".BAT", ".CMD"];

pub fn names_to_try(name: &OsStr, pathext: Option<&OsStr>) -> Vec<OsString> {
    let Some(pathext) = pathext else {
        return vec![name.to_owned()];
    };
    let name_bytes = name.as_encoded_bytes();
    if name_bytes.contains(&b':') {
        return Vec::new();
    }
    let listed = extensions(pathext);
    let extensions = if listed.is_empty() { DEFAULT_PATHEXT.to_vec() } else { listed };
    if extensions.iter().any(|ext| ends_with_ignore_case(name_bytes, ext)) {
        return vec![name.to_owned()];
    }
    extensions
        .iter()
        .map(|ext| {
            let mut full = name.to_owned();
            full.push(ext);
            full
        })
        .collect()
}

fn extensions(pathext: &OsStr) -> Vec<&str> {
    pathext
        .as_encoded_bytes()
        .split(|byte| *byte == b';')
        .filter_map(|item| std::str::from_utf8(item).ok())
        .filter(|item| item.len() > 1 && item.starts_with('.'))
        .collect()
}

fn ends_with_ignore_case(name: &[u8], ext: &str) -> bool {
    name.len()
        .checked_sub(ext.len())
        .is_some_and(|start| name[start..].eq_ignore_ascii_case(ext.as_bytes()))
}
