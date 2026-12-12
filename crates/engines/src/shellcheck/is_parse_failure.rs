pub(crate) fn is_parse_failure(level: &str, code: u32) -> bool {
    level == "error" && (1000..=1999).contains(&code)
}
