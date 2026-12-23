use super::try_append_under_home;
use std::path::Path;

pub(crate) fn append_under_home(
    files: &dyn ports::Files,
    home: Option<&Path>,
    folders: &[&str],
    file_name: &str,
    line: &str,
) -> bool {
    home.filter(|home| !home.as_os_str().is_empty())
        .is_some_and(|home| try_append_under_home(files, home, folders, file_name, line).is_ok())
}
