//! `accept_row`: one row of the tested-lines file (00-lines.txt) that scripts/accept.sh reads:
//! `engine|lines|version|line`. Pure; its unit test is accept_row_tests.rs.

use rules::Engine;

/// The row for `engine`, no trailing newline: its name, its tested lines joined with `,`, the version field and the
/// line field. `None` (not available) gives `none|untested`; `Some(Err(_))` (available, version not read) gives
/// `unreadable|untested`; `Some(Ok(word))` gives the word and its tested line, or `untested`. A word holding `|`, `\n`
/// or `\r` would break the row's fields, so it is written as `unreadable|untested`.
pub fn accept_row(engine: Engine, version: Option<Result<&str, &str>>) -> String {
    let (word, line) = match version {
        None => ("none", "untested"),
        Some(Ok(word)) if !word.contains(['|', '\n', '\r']) => {
            (word, engines::tested_line(engine, word).unwrap_or("untested"))
        }
        Some(_) => ("unreadable", "untested"),
    };
    format!("{}|{}|{word}|{line}", engine.name(), engines::entry_of(engine).lines.join(","))
}
