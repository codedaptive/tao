// codechi:test zit
use super::baseline_set_digest::baseline_set_digest;
use super::baseline_set::BaselineSet;
use super::comments_1::COMMENTS_1;
use super::comments_2::COMMENTS_2;
use super::load_set::load_set;
use super::standard_2::STANDARD_2;
use super::standard_3::STANDARD_3;
use crate::Severity;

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

#[test]
fn comment_rule_severity_by_set_version() {
    for (set, expected) in [
        (&STANDARD_2, Severity::Error),
        (&COMMENTS_1, Severity::Error),
        (&STANDARD_3, Severity::Warning),
        (&COMMENTS_2, Severity::Warning),
    ] {
        let (rules, _) = load_set(set).unwrap();
        for id in COMMENT_IDS {
            let rule = rules.iter().find(|rule| rule.id == id).expect(id);
            assert_eq!(rule.severity, expected, "{}@{}: {id}", set.name, set.version);
        }
    }
}

#[test]
fn comments_1_holds_only_the_ten_comment_rules_unchanged_from_standard_2() {
    assert_comment_rules(&COMMENTS_1, &STANDARD_2);
}

fn assert_comment_rules(comments: &BaselineSet, standard: &BaselineSet) {
    let (comments, _) = load_set(comments).unwrap();
    let (standard, _) = load_set(standard).unwrap();
    assert_eq!(comments.len(), COMMENT_IDS.len());
    for (rule, id) in comments.iter().zip(COMMENT_IDS) {
        assert_eq!(rule.id, id);
        let original = standard.iter().find(|r| r.id == id).expect(id);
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
        assert_eq!(rule.enforces, original.enforces, "{id}");
        assert_eq!(rule.leaves, original.leaves, "{id}");
        assert_eq!(rule.fix, original.fix, "{id}");
        assert_eq!(rule.embedded_text, original.embedded_text, "{id}");
        assert_eq!(rule.embedded_cases, original.embedded_cases, "{id}");
        assert_eq!(rule.failing_params, original.failing_params, "{id}");
        assert_eq!(rule.passing_params, original.passing_params, "{id}");
    }
}

#[test]
fn comments_1_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&COMMENTS_1),
        0x2513_31c9_83d6_94c1,
        "comments@1 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in comments@2 or later instead."
    );
}

#[test]
fn comments_2_holds_only_the_ten_comment_rules_unchanged_from_standard_3() {
    assert_comment_rules(&COMMENTS_2, &STANDARD_3);
}

#[test]
fn comments_2_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&COMMENTS_2),
        0x816d_6677_b2d3_b62b,
        "comments@2 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in comments@3 instead."
    );
}
