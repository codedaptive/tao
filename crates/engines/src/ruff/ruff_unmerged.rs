use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn ruff_unmerged(_: &Entry, _: &Rule, _: &Path, _: &Host) -> Result<Vec<Hit>, Stop> {
    Err(Stop::Failed {
        code: None,
        stderr: "a ruff rule runs only under the merge with the project's ruff settings".into(),
    })
}
