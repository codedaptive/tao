//! `write_head_once`: the head part of the `make accept` report, written once per run, to `00-head.md` in the parts
//! folder, by `write_head_into`; `scripts/accept.sh` puts the commit, the date and the test run's exit code above it.

use std::path::Path;
use std::sync::Once;

use crate::write_head_into::write_head_into;

static HEAD: Once = Once::new();

/// Writes the head part into `parts` the first time it is called in this run; later calls do nothing.
pub fn write_head_once(parts: &Path) {
    HEAD.call_once(|| write_head_into(parts));
}
