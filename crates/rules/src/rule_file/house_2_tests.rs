// codechi:test zut

use super::baseline_set_digest::baseline_set_digest;
use super::house_1_tests::{expected_rows as house_1_rows, house_rows, Row};
use super::house_2::HOUSE_2;
use super::load_set::load_set;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases};
use crate::{Kind, Rule, Severity};

fn rules() -> Vec<Rule> {
    load_set(&HOUSE_2).unwrap_or_else(|p| panic!("house@2 has problems: {p:?}")).0
}

/// The 39 rules: house@1's 36 unchanged and in their order, then the three register-citation rules.
fn expected_rows() -> Vec<Row<'static>> {
    let citation = |id, check, path| {
        (id, "ast-grep", check, Kind::Quality, Severity::Warning, toml::Table::new(), Vec::new(), true, path, 4)
    };
    let mut rows = house_1_rows();
    rows.extend([
        citation("tm-house-no-register-citation-rust", "ast-grep/tm-house-no-register-citation-rust.yml", "meter.rs"),
        citation("tm-house-no-register-citation-swift", "ast-grep/tm-house-no-register-citation-swift.yml", "MeterTests.swift"),
        citation("tm-house-no-register-citation-python", "ast-grep/tm-house-no-register-citation-python.yml", "test_meter.py"),
    ]);
    rows
}

#[test]
fn house_2_rules_come_back_in_set_order_as_written() {
    assert_eq!(house_rows(&rules()), expected_rows());
}

#[test]
fn every_house_2_rule_carries_both_cases_for_itself() {
    assert_both_cases(&rules());
}

#[test]
fn every_house_2_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&rules());
}

#[test]
fn house_2_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&HOUSE_2),
        // The digest of house@2 as released in v0.5.0.
        0x6053_eb6c_42e4_1665,
        "house@2 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in house@3 instead."
    );
}
