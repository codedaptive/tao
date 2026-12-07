//! `ReportError`: why a report against a base could not be built.

use std::path::PathBuf;

/// Why `build_report_with_no_files` or `build_report_compared` gave no report.
#[derive(Debug)]
pub enum ReportError {
    /// A ccvcslib question failed: the working-copy top, the added lines, the untracked entries, the paths changed
    /// since the base or a base file's bytes.
    Vcs(ccvcslib::VcsError),
    /// The rule file's folder or the repository top could not be canonicalized, or the folder is not inside the top.
    Folder { folder: PathBuf, why: String },
}
