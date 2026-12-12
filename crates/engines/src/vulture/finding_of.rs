pub(crate) fn finding_of(line: &str) -> Option<(&str, u32, &str)> {
    let (rest, confidence) = line.strip_suffix("% confidence)")?.rsplit_once(" (")?;
    if confidence.is_empty() || !confidence.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    rest.match_indices(':').find_map(|(at, _)| {
        let after = &rest[at + 1..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let message = after[digits..].strip_prefix(": ")?;
        Some((&rest[..at], after[..digits].parse().ok()?, message))
    })
}
