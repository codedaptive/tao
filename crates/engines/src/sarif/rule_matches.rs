pub(crate) fn rule_matches(check: &str, id: &str) -> bool {
    check == "ALL" || check.split(',').any(|part| part == id)
}
