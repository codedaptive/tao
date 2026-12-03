//! `refused_folder_why`: the why for a state folder cctao will not keep its install record under.

use std::path::Path;

/// `<folder> <what>, not a folder cctao keeps its install record under`.
pub(crate) fn refused_folder_why(folder: &Path, what: &str) -> String {
    format!("{} {what}, not a folder cctao keeps its install record under", folder.display())
}
