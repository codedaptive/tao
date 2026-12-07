//! Unit tests for git_refusal.rs: `test_ratio` and `co_change` are the checks not refused; the reason is written out
//! from the contract.

use super::git_refusal;

#[test]
fn only_test_ratio_and_co_change_are_not_refused() {
    let cases = [
        ("test_ratio", None),
        ("co_change", None),
        ("other", Some("git check `other` is not one git counts: the git entry checks only `test_ratio` and `co_change`")),
        (
            "test-ratio",
            Some("git check `test-ratio` is not one git counts: the git entry checks only `test_ratio` and `co_change`"),
        ),
        (
            "co-change",
            Some("git check `co-change` is not one git counts: the git entry checks only `test_ratio` and `co_change`"),
        ),
        ("", Some("git check `` is not one git counts: the git entry checks only `test_ratio` and `co_change`")),
    ];
    for (check, want) in cases {
        assert_eq!(git_refusal(check), want.map(str::to_string), "{check}");
    }
}
