//! `append_under_home`: adds one line to a file in a folder under the home folder, as every file cctao writes there is
//! written, when a failure to write it must not stop the run.
//! Tested through append_savings_log in integration/append_savings_log_tests.rs, its same-file check in
//! integration/same_file_tests.rs, and through the telemetry file in tests/world/telemetry_real.rs.

use std::path::Path;

use super::try_append_under_home;

/// Appends `line` to `<home>/<folders...>/<file_name>` with `try_append_under_home`, which has the looks and refusals.
/// Returns whether the complete line was written: false when there is no home folder or it is empty, on a refusal, or
/// on any failure, which is otherwise silent.
pub(crate) fn append_under_home(home: Option<&Path>, folders: &[&str], file_name: &str, line: &str) -> bool {
    // These files are a convenience: a check never fails or prints because one could not be written.
    home.filter(|home| !home.as_os_str().is_empty())
        .is_some_and(|home| try_append_under_home(home, folders, file_name, line).is_ok())
}
