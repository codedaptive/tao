// codechi:test zut

use super::allow_names_check;

#[test]
fn an_allow_naming_the_rules_own_check_is_the_why_and_any_other_is_none() {
    let rows = [
        (
            "exact match",
            "clippy::bool_comparison",
            r#"allow = ["clippy::bool_comparison"]"#,
            Some("clippy param `allow` names the rule's own check `clippy::bool_comparison` (as `clippy::bool_comparison`): cctao runs the check with --force-warn, which no allow undoes; except a finding with an exception in the rule file, which every report counts"),
        ),
        (
            "dashed allow after another lint",
            "clippy::bool_comparison",
            r#"allow = ["clippy::module_inception", "clippy::bool-comparison"]"#,
            Some("clippy param `allow` names the rule's own check `clippy::bool_comparison` (as `clippy::bool-comparison`): cctao runs the check with --force-warn, which no allow undoes; except a finding with an exception in the rule file, which every report counts"),
        ),
        (
            "dashed check",
            "unused-variables",
            r#"allow = ["unused_variables"]"#,
            Some("clippy param `allow` names the rule's own check `unused-variables` (as `unused_variables`): cctao runs the check with --force-warn, which no allow undoes; except a finding with an exception in the rule file, which every report counts"),
        ),
        ("another lint", "clippy::bool_comparison", r#"allow = ["clippy::module_inception"]"#, None),
        ("no allow", "clippy::bool_comparison", "", None),
        ("warnings", "warnings", r#"allow = ["warnings"]"#, None),
        ("allow not a list", "clippy::bool_comparison", r#"allow = "clippy::bool_comparison""#, None),
    ];
    for (name, check, params, want) in rows {
        let params: toml::Table = toml::from_str(params).unwrap();
        assert_eq!(allow_names_check(check, &params).as_deref(), want, "{name}");
    }
}
