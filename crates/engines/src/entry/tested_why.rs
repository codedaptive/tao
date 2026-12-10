//! `tested_why`: why an engine's version is not one cctao was tested with.

use super::{above_newest, line_of, Entry};

/// `None` when `version` lies in one of `entry.lines`, by `line_of`'s match, or is above the newest of them
/// (`above_newest`: it runs, untested, and `newer_warning` warns of it). Otherwise the why: the untested one naming
/// the version, cctao's version and the lines joined with ", "; or, for no version (`None`, the probe read none), the
/// cannot-read one. cctao's version is this crate's `CARGO_PKG_VERSION`, fixed when it is built, never read at run
/// time.
pub(crate) fn tested_why(entry: &Entry, version: Option<&str>) -> Option<String> {
    let name = entry.name;
    let Some(version) = version else {
        return Some(format!("cannot read {name}'s version, so cctao cannot tell it was tested"));
    };
    if line_of(entry.lines, version).is_some() || above_newest(entry.lines, version) {
        return None;
    }
    Some(format!(
        "{name} {version} is not a version cctao {} was tested with ({}); install one of those, or a cctao tested with \
         {version}",
        env!("CARGO_PKG_VERSION"),
        entry.lines.join(", ")
    ))
}
