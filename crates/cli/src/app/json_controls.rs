use std::borrow::Cow;
use std::fmt::Write;

pub(crate) fn json_controls(json: &str) -> Cow<'_, str> {
    let mut escaped = String::new();
    let mut start = 0;
    for (index, c) in json.char_indices() {
        if ('\u{7f}'..='\u{9f}').contains(&c) {
            escaped.push_str(&json[start..index]);
            let _ = write!(escaped, "\\u{:04x}", u32::from(c));
            start = index + c.len_utf8();
        }
    }
    if start == 0 {
        return Cow::Borrowed(json);
    }
    escaped.push_str(&json[start..]);
    Cow::Owned(escaped)
}
