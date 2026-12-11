//! `files_in_folder`: the regular files git lists for a rule file's folder, tracked plus untracked files git does not
//! ignore, relative to it, for its callers `run_rules_counted_with`, `no_file_rules` and ESLint's `run_eslint`. It runs
//! git, so its tests are the zone integration tests tests/no_file_flag.rs, tests/no_file_rules.rs and
//! integration/files_in_folder_tests.rs and it has no unit-test sibling.

use crate::is_regular_file::is_regular_file;
use crate::listed_in_folder::listed_in_folder;
use rules::RelPath;
use std::path::Path;

/// The entries `listed_in_folder` gives for `folder` (canonical), relative to it, kept only where there is a regular
/// file to check. A symlink, or a path under a symlinked folder, is not listed (`is_regular_file`), whatever it points
/// at. The untracked files git does not ignore count, so a rule whose paths match only such a file still has a file to
/// check. None when git cannot list them: then no rule is decided by its paths and every rule runs.
pub(crate) fn files_in_folder(folder: &Path) -> Option<Vec<RelPath>> {
    let (top, mut files) = listed_in_folder(folder)?;
    files.retain(|path| is_regular_file(&top, &folder.join(path.as_str())));
    Some(files)
}
