//! `settings_held`: whether a path given to gitleaks holds gitleaks settings of its own. It reads the disk; its proof
//! is tests/narrow.rs (gitleaks_subfolder_ignore_does_not_hide_findings), beside a unit test of the cases that need none.

use rules::RelPath;
use std::path::Path;

/// gitleaks' own settings files, which it reads from the path it scans.
const SETTINGS: [&str; 2] = [".gitleaks.toml", ".gitleaksignore"];

/// True when some entry of `only` (relative to `folder`, the rule file's folder) holds a `.gitleaks.toml` or a
/// `.gitleaksignore`. gitleaks given that path would read settings the run over the folder never reads, so such a
/// rule is not narrowed: it runs over the folder and its findings are cut to the paths.
pub(crate) fn settings_held(folder: &Path, only: &[RelPath]) -> bool {
    only.iter().any(|entry| SETTINGS.iter().any(|name| folder.join(entry.as_str()).join(name).exists()))
}
