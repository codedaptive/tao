//! `tested_why`: why an engine's version is not one cctao was tested with.

use super::Entry;

/// `None` when `version` lies in one of `entry.lines`: split on `.`, it begins with every part of the line, part by
/// part, compared as text (line `0.17` takes `0.17`, `0.17.0` and `0.17.4`, never `0.170.1`; clippy's three-part line
/// `0.1.95` takes `0.1.95`, never `0.1.94` or `0.1.96`). A version with fewer parts than a line is not in it.
/// Otherwise the why: the untested
/// one naming the version, cctao's version and the lines joined with ", "; or, for no version (`None`, the probe read
/// none), the cannot-read one. cctao's version is this crate's `CARGO_PKG_VERSION`, fixed when it is built, never read
/// at run time.
pub(crate) fn tested_why(entry: &Entry, version: Option<&str>) -> Option<String> {
    let name = entry.name;
    let Some(version) = version else {
        return Some(format!("cannot read {name}'s version, so cctao cannot tell it was tested"));
    };
    let parts: Vec<&str> = version.split('.').collect();
    if entry.lines.iter().any(|line| line.split('.').enumerate().all(|(at, part)| parts.get(at) == Some(&part))) {
        return None;
    }
    Some(format!(
        "{name} {version} is not a version cctao {} was tested with ({}); install one of those, or a cctao tested with \
         {version}",
        env!("CARGO_PKG_VERSION"),
        entry.lines.join(", ")
    ))
}
