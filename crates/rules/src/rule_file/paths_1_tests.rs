// codechi:test zut
use super::load_set::load_set;
use super::paths_1::PATHS_1;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases};
use crate::{Kind, Severity};

#[test]
fn paths_1_loads_the_eight_rules_in_order_with_their_scopes_and_cases() {
    let (rules, _) = load_set(&PATHS_1).unwrap();
    assert_both_cases(&rules);
    assert_ast_grep_yaml(&rules);
    let row = |id, check, paths: Vec<&'static str>, extra: Vec<&'static str>, file, line| {
        let mut exclude = vec!["**/tests/**", "**/test/**", "**/fixtures/**", "**/testdata/**"];
        exclude.extend(extra);
        (id, "ast-grep", check, Kind::Quality, Severity::Warning, false, paths, exclude, file, line)
    };
    let web = vec!["**/*.test.*", "**/*.spec.*", "**/__tests__/**"];
    let expected = [
        row("tm-paths-hardcoded-rust", "ast-grep/tm-paths-hardcoded-rust.yml",
            vec!["**/*.rs"], vec!["**/*_tests.rs"], "paths.rs", 1),
        row("tm-paths-hardcoded-swift", "ast-grep/tm-paths-hardcoded-swift.yml",
            vec!["**/*.swift"], vec!["**/*Tests/**"], "paths.swift", 1),
        row("tm-paths-hardcoded-python", "ast-grep/tm-paths-hardcoded-python.yml",
            vec!["**/*.py", "**/*.pyi"], vec!["**/test_*.py", "**/*_test.py", "**/conftest.py"], "paths.py", 1),
        row("tm-paths-hardcoded-javascript", "ast-grep/tm-paths-hardcoded-javascript.yml",
            vec!["**/*.js", "**/*.mjs", "**/*.cjs", "**/*.jsx"], web.clone(), "paths.js", 1),
        row("tm-paths-hardcoded-typescript", "ast-grep/tm-paths-hardcoded-typescript.yml",
            vec!["**/*.ts", "**/*.mts", "**/*.cts"], web, "paths.ts", 1),
        row("tm-paths-hardcoded-go", "ast-grep/tm-paths-hardcoded-go.yml",
            vec!["**/*.go"], vec!["**/*_test.go"], "paths.go", 2),
        row("tm-paths-hardcoded-c", "ast-grep/tm-paths-hardcoded-c.yml",
            vec!["**/*.c", "**/*.h"], vec![], "paths.c", 1),
        row("tm-paths-hardcoded-cpp", "ast-grep/tm-paths-hardcoded-cpp.yml",
            vec!["**/*.cc", "**/*.cpp", "**/*.cxx", "**/*.hh", "**/*.hpp"], vec![], "paths.cpp", 1),
    ];
    assert_eq!(rules.len(), expected.len());
    for (rule, wanted) in rules.iter().zip(expected) {
        let finding = &rule.cases().unwrap().expected;
        let actual = (
            rule.id.as_str(), rule.engine.name(), rule.check.as_str(), rule.kind, rule.severity, rule.only_with_base,
            rule.paths.iter().map(String::as_str).collect::<Vec<_>>(),
            rule.exclude.iter().map(String::as_str).collect::<Vec<_>>(), finding.path.as_str(), finding.line,
        );
        assert_eq!(actual, wanted, "{}", rule.id);
    }
}

#[test]
fn paths_1_yaml_warns_for_every_language() {
    for (path, yaml) in PATHS_1.yaml {
        assert!(yaml.lines().any(|line| line == "severity: warning"), "{path}");
    }
}
