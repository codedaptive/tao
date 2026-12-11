//! `write_newer_warnings`: one stderr line per engine whose version is newer than engines tested.

use std::io::Write;

/// Writes `engines::newer_warning`'s text and a newline on `err` for each engine of `engines` whose version is newer
/// than every line engines tested, once per engine, in the order each engine is first seen. An entry with no version
/// gets no line. Write errors are ignored: a closed pipe is not cctao's failure.
pub(crate) fn write_newer_warnings(engines: &[report::EngineVersion], err: &mut dyn Write) {
    let mut seen = Vec::new();
    for one in engines {
        if seen.contains(&one.engine) {
            continue;
        }
        seen.push(one.engine);
        if let Some(warning) = one.version.as_deref().and_then(|v| engines::newer_warning(one.engine, v)) {
            let _ = writeln!(err, "{warning}");
        }
    }
}
