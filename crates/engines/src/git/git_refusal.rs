pub(crate) fn git_refusal(check: &str) -> Option<String> {
    if matches!(check, "test_ratio" | "co_change" | "line_refs" | "change_adds") {
        return None;
    }
    Some(format!("git check `{check}` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`"))
}
