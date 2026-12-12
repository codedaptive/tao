pub(crate) fn not_taken(code: &str, message: &str, check: &str) -> bool {
    let first = message.split('`').nth(1);
    matches!(code, "E0602" | "renamed_and_removed_lints")
        && (first == Some(check) || first == Some(check.replace('-', "_").as_str()))
}
