//! `RuleRun::with_files`: set the files a rule run's check run checked.

use super::RuleRun;
use rules::RelPath;

impl RuleRun {
    /// This run with `files` set to `files`, sorted and with duplicates removed; every other field is kept as it is.
    /// A builder, as `with_no_files` and `with_cause` are, so a run is built in one expression from `new`.
    pub fn with_files(self, mut files: Vec<RelPath>) -> Self {
        files.sort();
        files.dedup();
        Self { files: Some(files), ..self }
    }
}
