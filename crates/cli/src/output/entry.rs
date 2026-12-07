//! `Entry`: a file or folder under the home folder and what a look at it found. Data only, with no behaviour; covered
//! by state_text_tests.rs and state_json_tests.rs.

use super::Seen;
use std::path::PathBuf;

/// A file or folder's path and what a look at it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry<T> {
    pub path: PathBuf,
    pub seen: Seen<T>,
}
