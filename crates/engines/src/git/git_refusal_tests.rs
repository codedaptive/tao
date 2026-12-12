use super::git_refusal;

#[test]
fn only_implemented_checks_are_not_refused() {
    let cases = [
        ("test_ratio", None),
        ("co_change", None),
        ("change_adds", None),
        ("line_refs", Some("git check `line_refs` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`")),
        ("other", Some("git check `other` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`")),
        (
            "test-ratio",
            Some("git check `test-ratio` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`"),
        ),
        (
            "co-change",
            Some("git check `co-change` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`"),
        ),
        ("", Some("git check `` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`")),
    ];
    for (check, want) in cases {
        assert_eq!(git_refusal(check), want.map(str::to_string), "{check}");
    }
}
