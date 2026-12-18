// codechi:test zit
use super::baseline_set_digest::baseline_set_digest;
use super::load_set::load_set;
use super::standard_1_tests::{expected_rows as standard_1_rows, Row};
use super::standard_2::STANDARD_2;
use super::standard_3::STANDARD_3;
use crate::{Engine, Kind, Rule, Severity};

fn rules() -> Vec<Rule> {
    load_set(&STANDARD_2).unwrap_or_else(|p| panic!("standard@2 has problems: {p:?}")).0
}

fn expected_rows(comment_severity: Severity) -> Vec<Row<'static>> {
    let comment = |id, check, path| {
        (id, "ast-grep", check, Kind::Quality, comment_severity, toml::Table::new(), true, path, 3)
    };
    let mut rows = standard_1_rows();
    rows.extend([
        comment("tm-change-adds-comment-rust", "ast-grep/tm-change-adds-comment-rust.yml", "worker.rs"),
        comment("tm-change-adds-comment-swift", "ast-grep/tm-change-adds-comment-swift.yml", "Worker.swift"),
        comment("tm-change-adds-comment-python", "ast-grep/tm-change-adds-comment-python.yml", "worker.py"),
        comment("tm-change-adds-comment-javascript", "ast-grep/tm-change-adds-comment-javascript.yml", "worker.js"),
        comment("tm-change-adds-comment-typescript", "ast-grep/tm-change-adds-comment-typescript.yml", "worker.ts"),
        comment("tm-change-adds-comment-go", "ast-grep/tm-change-adds-comment-go.yml", "worker.go"),
        comment("tm-change-adds-comment-c", "ast-grep/tm-change-adds-comment-c.yml", "worker.c"),
        comment("tm-change-adds-comment-cpp", "ast-grep/tm-change-adds-comment-cpp.yml", "worker.cpp"),
        comment("tm-change-adds-doc-comment-rust", "ast-grep/tm-change-adds-doc-comment-rust.yml", "api.rs"),
        comment("tm-change-adds-doc-comment-swift", "ast-grep/tm-change-adds-doc-comment-swift.yml", "Api.swift"),
    ]);
    rows
}

#[test]
fn standard_2_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&rules()), expected_rows(Severity::Error));
}

fn rule_rows(rules: &[Rule]) -> Vec<Row<'_>> {
    rules
        .iter()
        .map(|rule| {
            let expected = &rule.cases().unwrap_or_else(|| panic!("{} has no cases", rule.id)).expected;
            (
                rule.id.as_str(),
                rule.engine.name(),
                rule.check.as_str(),
                rule.kind,
                rule.severity,
                rule.params.clone(),
                rule.only_with_base,
                expected.path.as_str(),
                expected.line,
            )
        })
        .collect()
}

#[test]
fn every_standard_2_rule_carries_both_cases_for_itself() {
    assert_both_cases(&rules());
}

fn assert_both_cases(rules: &[Rule]) {
    let found: Vec<_> = rules
        .iter()
        .map(|rule| {
            let cases = rule.cases().map(|c| (!c.failing.is_empty(), !c.passing.is_empty(), c.expected.rule_id.as_str()));
            (rule.id.as_str(), cases)
        })
        .collect();
    let expected: Vec<_> = rules.iter().map(|rule| (rule.id.as_str(), Some((true, true, rule.id.as_str())))).collect();
    assert_eq!(found, expected);
}

#[test]
fn every_standard_2_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&rules());
}

fn assert_ast_grep_yaml(rules: &[Rule]) {
    let found: Vec<_> = rules.iter().map(|rule| (rule.id.as_str(), rule.embedded_yaml().is_some())).collect();
    let expected: Vec<_> = rules.iter().map(|rule| (rule.id.as_str(), rule.engine == Engine::AstGrep)).collect();
    assert_eq!(found, expected);
}

#[test]
fn standard_2_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&STANDARD_2),
        0xedce_59e0_c41b_2b7c,
        "standard@2 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in standard@3 or later instead."
    );
}

fn standard_3_rules() -> Vec<Rule> {
    load_set(&STANDARD_3).unwrap_or_else(|p| panic!("standard@3 has problems: {p:?}")).0
}

#[test]
fn standard_3_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&standard_3_rules()), expected_rows(Severity::Warning));
}

#[test]
fn every_standard_3_rule_carries_both_cases_for_itself() {
    assert_both_cases(&standard_3_rules());
}

#[test]
fn every_standard_3_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&standard_3_rules());
}

#[test]
fn each_comment_rule_passes_its_level_line_on_line_one() {
    let rules = standard_3_rules();
    for (id, path, line) in [
        ("tm-change-adds-comment-rust", "level.rs", "// codechi:test zut"),
        ("tm-change-adds-comment-swift", "Level.swift", "// codechi:test zut"),
        ("tm-change-adds-comment-python", "level.py", "# codechi:test zut"),
        ("tm-change-adds-comment-javascript", "level.js", "// codechi:test zut"),
        ("tm-change-adds-comment-typescript", "level.ts", "// codechi:test zut"),
        ("tm-change-adds-comment-go", "level.go", "// codechi:test zut"),
        ("tm-change-adds-comment-c", "level.c", "// codechi:test zut"),
        ("tm-change-adds-comment-cpp", "level.cpp", "// codechi:test zut"),
    ] {
        let rule = rules.iter().find(|rule| rule.id == id).expect(id);
        let file = rule.cases().expect(id).passing.iter().find(|file| file.path == path).expect(path);
        assert_eq!(file.text.lines().next(), Some(line), "{id}: {path}");
    }
}

#[test]
fn standard_3_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&STANDARD_3),
        0x4678_3fc9_e745_cfb4,
        "standard@3 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in standard@4 instead."
    );
}
