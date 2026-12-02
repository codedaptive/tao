//! `git_refusal`: why cctao refuses a git rule's check, if it does.

/// None for `test_ratio` and `co_change`, the two checks the git entry makes; any other check is refused with a reason
/// naming it, so a misspelt check fails before anything runs rather than reading clean.
pub(crate) fn git_refusal(check: &str) -> Option<String> {
    if matches!(check, "test_ratio" | "co_change") {
        return None;
    }
    Some(format!("git check `{check}` is not one git counts: the git entry checks only `test_ratio` and `co_change`"))
}
