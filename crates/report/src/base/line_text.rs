//! `line_text`: the bytes of one line of a file's bytes.

/// The bytes of line `line` (1-based) of `bytes`, lines split at `\n`; empty past the end. A `\r` before the `\n` is
/// dropped, as the key reads the line.
pub(crate) fn line_text(bytes: &[u8], line: u32) -> Vec<u8> {
    usize::try_from(line)
        .ok()
        .and_then(|line| line.checked_sub(1))
        .and_then(|index| bytes.split(|byte| *byte == b'\n').nth(index))
        .map_or_else(Vec::new, |text| text.strip_suffix(b"\r").unwrap_or(text).to_vec())
}
