//! `toml_string`: a string written as a TOML string.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

/// `text` as a one-line TOML string, valid as a value and as a key: quoted and escaped, so no text can end the string
/// or add a key of its own. A literal string (`'win\*.py'`) for text holding a backslash or a double quote, no
/// apostrophe and no control character, which a literal string holds unescaped; else a basic string (`"it's\\x"`).
/// Written by hand because toml's own writer picks a multi-line string for some text, which no key may be.
pub(super) fn toml_string(text: &str) -> String {
    let plain = !text.contains('\'') && !text.chars().any(char::is_control);
    if plain && (text.contains('\\') || text.contains('"')) {
        return format!("'{text}'");
    }
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
