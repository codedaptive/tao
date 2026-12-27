use super::absent_engines::absent_engines;

#[test]
fn absent_engines_reports_missing_programs_in_fixture_order() {
    for (label, expected, wrapped, missing) in [
        ("all present", vec!["ruff", "cargo"], vec!["cargo".into(), "ruff".into()], vec![]),
        ("one absent", vec!["swiftlint", "ruff"], vec!["ruff".into()], vec!["swiftlint"]),
        ("none wrapped", vec!["swiftlint", "ruff"], vec![], vec!["swiftlint", "ruff"]),
        ("empty expected", vec![], vec![], vec![]),
        ("extra wrapper", vec!["ruff"], vec!["ruff".into(), "cargo".into()], vec![]),
    ] {
        assert_eq!(absent_engines(&expected, &wrapped), missing, "{label}");
    }
}
