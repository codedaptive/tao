//! `toml_quoted`: a text as a TOML basic string.

/// `text` between double quotes, with `\` as `\\`, `"` as `\"`, newline, carriage return and tab as `\n`, `\r`, `\t`,
/// every other control character (U+0000 to U+001F, U+007F) as `\uXXXX` in uppercase hex, and every other character
/// as it is. A value with a raw quote or newline could add a setting of its own to a `--config` override (proof x1,
/// x3); escaped this way it stays one inert string (proof x2, x4, x5, x8).
pub(crate) fn toml_quoted(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for c in text.chars() {
        match c {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{0}'..='\u{1f}' | '\u{7f}' => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}
