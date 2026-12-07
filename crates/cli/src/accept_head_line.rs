//! `accept_head_line`: the accept report head's line for an engine cctao says is available: its version and the
//! tested line that version falls in, or `untested`. Pure; its unit test is accept_head_line_tests.rs.

use rules::Engine;

/// `- <engine>: <word> (tested line <L>)` when the version word read from the engine's probe is in its tested line
/// `L`, else `- <engine>: <word> (untested)`. An `Err` is the display text of a version that could not be read; it is
/// shown as it is, always `(untested)`, and never matched against the tested lines.
pub fn accept_head_line(engine: Engine, version: Result<&str, &str>) -> String {
    let name = engine.name();
    match version {
        Ok(word) => match engines::tested_line(engine, word) {
            Some(line) => format!("- {name}: {word} (tested line {line})"),
            None => format!("- {name}: {word} (untested)"),
        },
        Err(text) => format!("- {name}: {text} (untested)"),
    }
}
