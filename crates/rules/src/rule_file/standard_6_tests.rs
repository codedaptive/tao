// codechi:test zut
use super::load_set::load_set;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases, rule_rows};
use super::standard_4::STANDARD_4;
use super::standard_4_tests::{assert_comment_yaml_warnings, warning_rows};
use super::standard_5_tests::assert_swift_directives_added;
use super::standard_6::STANDARD_6;
use crate::Rule;

fn rules() -> Vec<Rule> {
    load_set(&STANDARD_6).unwrap_or_else(|p| panic!("standard@6 has problems: {p:?}")).0
}

#[test]
fn standard_6_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&rules()), warning_rows());
}

#[test]
fn every_standard_6_rule_carries_both_cases_for_itself() {
    assert_both_cases(&rules());
}

#[test]
fn every_standard_6_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&rules());
}

#[test]
fn standard_6_ast_grep_yaml_gives_the_comment_rules_as_warnings() {
    assert_comment_yaml_warnings(&rules());
}

#[test]
fn standard_6_adds_only_the_swift_directives_to_standard_4() {
    assert_swift_directives_added(&STANDARD_6, &STANDARD_4);
}
