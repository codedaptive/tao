use super::{above_newest, line_of, Entry};
use crate::entry_of::entry_of;
use rules::Engine;

pub fn older_warning(engine: Engine, version: &str) -> Option<String> {
    for_entry(entry_of(engine), version)
}

pub(super) fn for_entry(entry: &Entry, version: &str) -> Option<String> {
    if entry.lines.is_empty() || line_of(entry.lines, version).is_some() || above_newest(entry.lines, version) {
        return None;
    }
    Some(format!(
        "cctao: warning: {} {version} is older than cctao {} was tested with ({}); its findings may differ",
        entry.name,
        env!("CARGO_PKG_VERSION"),
        entry.lines.join(", ")
    ))
}
