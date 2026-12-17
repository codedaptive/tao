use super::{glob_capture, is_python_identifier, ResolveEntry};

pub(crate) fn declared_name_of(entry: &ResolveEntry, path: &str) -> Option<String> {
    entry.to.iter().find_map(|glob| glob_capture(glob, path))
        .filter(|name| is_python_identifier(name))
}
