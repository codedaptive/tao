use super::unlogged_engines::unlogged_engines;

#[test]
fn unlogged_engines_reports_only_missing_wrapped_programs_in_fixture_order() {
    let wrapped = ["cargo".to_owned(), "ruff".to_owned()];
    for (expected, logged, missing) in [
        (vec!["cargo", "ruff"], vec!["cargo".into(), "ruff".into()], vec![]),
        (vec!["cargo", "ruff"], vec!["cargo".into()], vec!["ruff"]),
        (vec!["swiftlint"], vec![], vec![]),
        (vec![], vec![], vec![]),
        (vec!["ruff", "cargo"], vec![], vec!["ruff", "cargo"]),
    ] {
        assert_eq!(unlogged_engines(&expected, &wrapped, &logged), missing, "{expected:?}, {logged:?}");
    }
}
