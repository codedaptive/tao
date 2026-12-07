//! `set_state_line`: the text of a config file with its top-level `state` set, every other byte kept.

/// Blanks as TOML has them: space and tab.
const BLANKS: [char; 2] = [' ', '\t'];

/// `text` with `state` set to `on`. `Err(why)`, one line as `parse_user_config` words it, when `text` is not TOML.
/// Otherwise, in the lines before the first table header (a line whose first non-blank character is `[`), the first
/// line whose key is `state` (bare, `"state"` or `'state'`) gets its value replaced, keeping its indentation, the key
/// as written, the blanks around `=` and any blanks and comment after the value. With no such line,
/// `state = true|false` and the text's line ending (CRLF when `text` holds one, else LF) go at the very top. The
/// result is parsed again: when it does not parse or its top-level `state` is not `on` (a multi-line value, a `[state]`
/// table, a dotted key), `Err("state is not a one-line key cctao can set")`.
pub(crate) fn set_state_line(text: &str, on: bool) -> Result<String, String> {
    text.parse::<toml::Table>()
        .map_err(|error| error.to_string().lines().next().unwrap_or_default().to_string())?;
    let value = if on { "true" } else { "false" };
    let set = match state_value(text) {
        Some((start, end)) => format!("{}{value}{}", &text[..start], &text[end..]),
        None => format!("state = {value}{}{text}", if text.contains("\r\n") { "\r\n" } else { "\n" }),
    };
    match set.parse::<toml::Table>().ok().and_then(|table| table.get("state").cloned()) {
        Some(toml::Value::Boolean(now)) if now == on => Ok(set),
        _ => Err("state is not a one-line key cctao can set".to_string()),
    }
}

/// The byte range in `text` of the value on the first `state` line before any table header.
fn state_value(text: &str) -> Option<(usize, usize)> {
    let mut line_start = 0;
    for line in text.split_inclusive('\n') {
        let body = line.strip_suffix('\n').unwrap_or(line);
        let body = body.strip_suffix('\r').unwrap_or(body);
        let rest = body.trim_start_matches(BLANKS);
        if rest.starts_with('[') {
            return None;
        }
        if let Some((start, end)) = value_in(rest) {
            let key_at = line_start + body.len() - rest.len();
            return Some((key_at + start, key_at + end));
        }
        line_start += line.len();
    }
    None
}

/// In `rest`, a line from its key on without its line ending, the value's byte range when the key is `state`.
fn value_in(rest: &str) -> Option<(usize, usize)> {
    let after_key = ["state", "\"state\"", "'state'"].iter().find_map(|key| rest.strip_prefix(key))?;
    let value = after_key.trim_start_matches(BLANKS).strip_prefix('=')?.trim_start_matches(BLANKS);
    let start = rest.len() - value.len();
    Some((start, start + value[..comment_at(value)].trim_end_matches(BLANKS).len()))
}

/// Where the comment in `value` starts (its length when there is none): the first `#` outside a string.
fn comment_at(value: &str) -> usize {
    let mut quote = None;
    let mut escaped = false;
    for (at, c) in value.char_indices() {
        match quote {
            Some('"') if escaped => escaped = false,
            Some('"') if c == '\\' => escaped = true,
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if c == '#' => return at,
            None if c == '"' || c == '\'' => quote = Some(c),
            None => {}
        }
    }
    value.len()
}
