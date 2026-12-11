//! `newer_warning`: the warning for an engine version above every line cctao was tested with.

use super::above_newest;
use crate::entry_of::entry_of;
use rules::Engine;

/// The warning for `engine` at `version` when the version is above the newest of its entry's tested lines
/// (`above_newest`): such an engine runs, untested. `None` for any other version, which is tested or not available.
/// Public as the seam for cli (to print it on stderr) and for the report's `tested` mark (`Some` means untested),
/// which cli would hand to report's `EngineVersion::with_tested`; this function sets no mark. cctao's version is this
/// crate's `CARGO_PKG_VERSION`, as in `tested_why`.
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
