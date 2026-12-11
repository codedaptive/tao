use super::above_newest;
use crate::entry_of::entry_of;
use rules::Engine;

pub fn newer_warning(engine: Engine, version: &str) -> Option<String> {
    let entry = entry_of(engine);
    above_newest(entry.lines, version).then(|| {
        format!(
            "cctao: warning: {} {version} is newer than cctao {} was tested with ({}); its findings may differ",
            entry.name,
            env!("CARGO_PKG_VERSION"),
            entry.lines.join(", ")
        )
    })
}
