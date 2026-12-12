pub(crate) fn clippy_matches(code: &str, level: &str, check: &str) -> bool {
    match check {
        "warnings" => level == "warning",
        _ => code == check.replace('-', "_"),
    }
}
