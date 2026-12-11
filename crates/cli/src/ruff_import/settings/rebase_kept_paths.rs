//! `rebase_kept_paths`: the relative paths and globs of the project's ruff settings made relative to tao-ruff.toml's
//! folder, which sits at or below the settings file's folder.

use std::collections::BTreeMap;
use toml::{Table, Value};

use super::push_new::push_new;
use super::ruff_settings_parts::RuffSettingsParts;

/// The keys holding paths, resolved from the settings file's folder.
const PATHS: [&str; 4] = ["extend", "cache-dir", "src", "namespace-packages"];
/// The keys holding globs; one with no `/` matches a base name anywhere, so it is not a path.
const GLOBS: [&str; 4] = ["exclude", "extend-exclude", "include", "extend-include"];

/// `parts` with every relative path in `others` (the `PATHS` and `GLOBS` keys, at the top level and under `lint`,
/// a string or a list of strings) and every `per_file_ignores` glob prefixed `../` `up` times, `up` being how many
/// folders the settings file's folder is above tao-ruff.toml's. A leading `./` is dropped first. Left as written:
/// an absolute path, a glob with no `/`, and a glob starting `**`, which match the same files from any folder;
/// every other key. Two globs that come out the same merge their codes. `up` 0 changes nothing.
pub(crate) fn rebase_kept_paths(parts: RuffSettingsParts, up: usize) -> RuffSettingsParts {
    if up == 0 {
        return parts;
    }
    let prefix = "../".repeat(up);
    let mut per_file_ignores: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (glob, codes) in parts.per_file_ignores {
        push_new(per_file_ignores.entry(rebased(&glob, true, &prefix)).or_default(), codes);
    }
    let mut others = parts.others;
    rebase_table(&mut others, &prefix);
    if let Some(Value::Table(lint)) = others.get_mut("lint") {
        rebase_table(lint, &prefix);
    }
    RuffSettingsParts { per_file_ignores, others, ..parts }
}

/// Rebases `table`'s `PATHS` and `GLOBS` values; a value of another type stays as written.
fn rebase_table(table: &mut Table, prefix: &str) {
    for (key, value) in table.iter_mut() {
        let glob = GLOBS.contains(&key.as_str());
        if !glob && !PATHS.contains(&key.as_str()) {
            continue;
        }
        match value {
            Value::String(path) => *path = rebased(path, glob, prefix),
            Value::Array(items) => {
                for item in items {
                    if let Value::String(path) = item {
                        *path = rebased(path, glob, prefix);
                    }
                }
            }
            _ => {}
        }
    }
}

/// `path` with `prefix` before it, unless it is absolute, or a `glob` with no `/` or starting `**`.
fn rebased(path: &str, glob: bool, prefix: &str) -> String {
    if path.starts_with('/') || (glob && (!path.contains('/') || path.starts_with("**"))) {
        return path.to_string();
    }
    format!("{prefix}{}", path.strip_prefix("./").unwrap_or(path))
}
