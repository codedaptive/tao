//! `char_count`: the characters (Unicode scalar values) of a text, as the savings count them.

/// The characters (Unicode scalar values) of `text`.
pub(crate) fn char_count(text: &str) -> u64 {
    u64::try_from(text.chars().count()).unwrap_or(u64::MAX)
}
