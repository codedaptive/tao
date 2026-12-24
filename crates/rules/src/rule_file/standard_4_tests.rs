// codechi:test zut
use super::load_set::load_set;
use super::standard_1_tests::Row;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases, expected_rows, rule_rows};
use super::standard_4::STANDARD_4;
use crate::{Rule, Severity};

const COMMENT_IDS: [&str; 10] = [
    "tm-change-adds-comment-rust",
    "tm-change-adds-comment-swift",
    "tm-change-adds-comment-python",
    "tm-change-adds-comment-javascript",
    "tm-change-adds-comment-typescript",
    "tm-change-adds-comment-go",
    "tm-change-adds-comment-c",
    "tm-change-adds-comment-cpp",
    "tm-change-adds-doc-comment-rust",
    "tm-change-adds-doc-comment-swift",
];

fn rules() -> Vec<Rule> {
    load_set(&STANDARD_4).unwrap_or_else(|p| panic!("standard@4 has problems: {p:?}")).0
}

#[test]
fn standard_4_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&rules()), warning_rows());
}

pub(super) fn warning_rows() -> Vec<Row<'static>> {
    expected_rows()
        .into_iter()
        .map(|mut row| {
            if COMMENT_IDS.contains(&row.0) {
                row.4 = Severity::Warning;
            }
            row
        })
        .collect()
}

#[test]
fn every_standard_4_rule_carries_both_cases_for_itself() {
    assert_both_cases(&rules());
}

#[test]
fn every_standard_4_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&rules());
}

#[test]
fn standard_4_ast_grep_yaml_gives_the_comment_rules_as_warnings() {
    assert_comment_yaml_warnings(&rules());
}

pub(super) fn assert_comment_yaml_warnings(rules: &[Rule]) {
    for id in COMMENT_IDS {
        let rule = rules.iter().find(|rule| rule.id == id).expect(id);
        let yaml = rule.embedded_yaml().expect(id);
        let mut severities = yaml.lines().filter(|line| line.trim_start().starts_with("severity:"));
        assert_eq!(severities.next(), Some("severity: warning"), "{id}");
        for line in severities {
            assert_eq!(line, "severity: warning", "{id}");
        }
    }
}
