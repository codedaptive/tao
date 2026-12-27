use super::unlogged_engines::unlogged_engines;

#[test]
fn unlogged_engines_reports_each_expected_program_that_logged_nothing_in_fixture_order() {
    for (expected, logged, missing) in [
        (vec!["cargo", "ruff"], vec!["cargo".into(), "ruff".into()], vec![]),
        (vec!["cargo", "ruff"], vec!["cargo".into()], vec!["ruff"]),
        (vec!["swiftlint"], vec![], vec!["swiftlint"]),
        (vec![], vec![], vec![]),
        (vec!["ruff", "cargo"], vec![], vec!["ruff", "cargo"]),
    ] {
        assert_eq!(unlogged_engines(&expected, &logged), missing, "{expected:?}, {logged:?}");
    }
}
