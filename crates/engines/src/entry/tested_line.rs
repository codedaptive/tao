//! `tested_line`: the tested line of an engine that a version is in.

use super::line_of;
use rules::Engine;

/// The tested line of `engine` (its entry's `lines`) that `version` is in, `None` when it is in none; the match is
/// `line_of`'s. It is public for cli, to name the line a found version was tested on.
pub fn tested_line(engine: Engine, version: &str) -> Option<&'static str> {
    line_of(crate::entry_of(engine).lines, version)
}
