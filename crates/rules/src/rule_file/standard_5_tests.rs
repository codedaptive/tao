// codechi:test zut
use super::baseline_set::BaselineSet;
use super::load_set::load_set;
use super::standard_2_tests::{assert_ast_grep_yaml, assert_both_cases, expected_rows, rule_rows};
use super::standard_3::STANDARD_3;
use super::standard_5::STANDARD_5;
use crate::Rule;

fn rules() -> Vec<Rule> {
    load_set(&STANDARD_5).unwrap_or_else(|p| panic!("standard@5 has problems: {p:?}")).0
}

#[test]
fn standard_5_rules_come_back_in_set_order_as_written() {
    assert_eq!(rule_rows(&rules()), expected_rows());
}

#[test]
fn every_standard_5_rule_carries_both_cases_for_itself() {
    assert_both_cases(&rules());
}

#[test]
fn every_standard_5_ast_grep_rule_and_only_those_carry_yaml() {
    assert_ast_grep_yaml(&rules());
}

#[test]
fn standard_5_comment_rules_pass_their_level_lines() {
    let rules = rules();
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
        let file = rule.cases().unwrap().passing.iter().find(|file| file.path == path).expect(path);
        assert_eq!(file.text.lines().next(), Some(line), "{id}: {path}");
    }
}

#[test]
fn standard_5_adds_only_the_swift_directives_to_standard_3() {
    assert_swift_directives_added(&STANDARD_5, &STANDARD_3);
}

pub(super) fn assert_swift_directives_added(new: &BaselineSet, source: &BaselineSet) {
    let (new, new_retired) = load_set(new).unwrap();
    let (source, source_retired) = load_set(source).unwrap();
    assert_eq!(new_retired, source_retired);
    assert_eq!(new.len(), source.len());
    for (rule, original) in new.iter().zip(&source) {
        let id = &rule.id;
        assert_eq!(id, &original.id);
        assert_eq!(rule.engine, original.engine, "{id}");
        assert_eq!(rule.check, original.check, "{id}");
        assert_eq!(rule.kind, original.kind, "{id}");
        assert_eq!(rule.severity, original.severity, "{id}");
        assert_eq!(rule.only_with_base, original.only_with_base, "{id}");
        assert_eq!(rule.paths, original.paths, "{id}");
        assert_eq!(rule.exclude, original.exclude, "{id}");
        assert_eq!(rule.kits, original.kits, "{id}");
        assert_eq!(rule.outside_kits, original.outside_kits, "{id}");
        assert_eq!(rule.config, original.config, "{id}");
        assert_eq!(rule.params, original.params, "{id}");
        assert_eq!(rule.required_params, original.required_params, "{id}");
        assert_eq!(rule.not_applicable, original.not_applicable, "{id}");
        assert_eq!(rule.leaves, original.leaves, "{id}");
        assert_eq!(rule.fix, original.fix, "{id}");
        assert_eq!(rule.failing_params, original.failing_params, "{id}");
        assert_eq!(rule.passing_params, original.passing_params, "{id}");
        assert_eq!(rule.library, original.library, "{id}");
        assert_eq!(rule.sample, original.sample, "{id}");
        if id != "tm-change-adds-comment-swift" {
            assert_eq!(rule.enforces, original.enforces, "{id}");
            assert_eq!(rule.embedded_text, original.embedded_text, "{id}");
            assert_eq!(rule.embedded_cases, original.embedded_cases, "{id}");
            continue;
        }
        let old = r"regex: '\A(//|/\*)\s*((swiftlint|swiftformat):|codechi:test\b)'";
        let updated = r"regex: '\A(//|/\*)\s*((swiftlint|swiftformat):|swift-tools-version:|swift-format-ignore|codechi:test\b)'";
        let source_yaml = original.embedded_text.unwrap();
        assert_eq!(source_yaml.matches(old).count(), 2);
        assert_eq!(rule.embedded_text.unwrap(), source_yaml.replace(old, updated));
        for directive in ["swift-tools-version:", "swift-format-ignore"] {
            assert!(rule.enforces.as_deref().unwrap().contains(directive));
            assert!(!original.enforces.as_deref().unwrap().contains(directive));
        }
        let cases = rule.embedded_cases.as_ref().unwrap();
        let old_cases = original.embedded_cases.as_ref().unwrap();
        assert_eq!(cases.failing, old_cases.failing);
        assert_eq!(cases.expected, old_cases.expected);
        assert_eq!(cases.passing.len(), old_cases.passing.len() + 1);
        assert_eq!(&cases.passing[..old_cases.passing.len()], &old_cases.passing);
        let package = cases.passing.last().unwrap();
        assert_eq!(package.path, "Package.swift");
        assert_eq!(package.text.lines().next(), Some("// swift-tools-version:5.9"));
        assert!(package.text.lines().any(|line| line == "// swift-format-ignore"));
    }
}
