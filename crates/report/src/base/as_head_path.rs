use std::collections::BTreeMap;

pub(super) fn as_head_path<'a>(renamed: &'a BTreeMap<String, String>, path: &'a str) -> &'a str {
    renamed.get(path).map_or(path, String::as_str)
}
