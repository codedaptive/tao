// codechi:test zut
use super::baseline_set_digest::baseline_set_digest;
use super::load_set::load_set;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases, expected_rows, rule_rows};
use super::standard_3::STANDARD_3;
use crate::Rule;

fn standard_3_rules() -> Vec<Rule> {
    load_set(&STANDARD_3).unwrap_or_else(|p| panic!("standard@3 has problems: {p:?}")).0
}

#[test]
fn standard_3_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&standard_3_rules()), expected_rows());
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
    assert_level_lines(&standard_3_rules());
}

pub(super) fn assert_level_lines(rules: &[Rule]) {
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
        0xca09_bb76_606b_5728,
        "standard@3 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in standard@4 instead."
    );
}
