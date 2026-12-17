// codechi:test zit
use crate::{Engine, RuleFile, Severity};
use std::path::Path;

#[test]
fn a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order() {
    let parsed = RuleFile::parse("version = 1\nbaseline = [\"comments@1\"]\n", Path::new("."));
    assert!(parsed.is_ok(), "comments@1 should parse: {parsed:?}");
    let file = parsed.unwrap();
    let rules = file.rules_in_order();
    assert_eq!(
        rules.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(),
        vec![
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
        ]
    );
    for rule in rules {
        assert_eq!(rule.severity, Severity::Error, "{}", rule.id);
        assert_eq!(rule.engine, Engine::AstGrep, "{}", rule.id);
        assert!(rule.only_with_base, "{}", rule.id);
    }
}

#[test]
fn comments_1_goes_with_standard_1_and_each_house_version() {
    let cases = [
        ("standard@1", "version = 1\nbaseline = [\"comments@1\", \"standard@1\"]\n"),
        ("house@1", "version = 1\nbaseline = [\"comments@1\", \"house@1\"]\n"),
        ("house@2", "version = 1\nbaseline = [\"comments@1\", \"house@2\"]\n"),
    ];
    let failures: Vec<_> = cases
        .into_iter()
        .filter_map(|(label, text)| RuleFile::parse(text, Path::new(".")).err().map(|problems| (label, problems)))
        .collect();
    assert!(failures.is_empty(), "each labelled row should parse: {failures:#?}");
}

#[test]
fn standard_2_with_comments_1_is_a_problem_for_each_comment_rule() {
    let parsed = RuleFile::parse("version = 1\nbaseline = [\"standard@2\", \"comments@1\"]\n", Path::new("."));
    assert!(parsed.is_err(), "the sets share ten rules");
    let problems = parsed.unwrap_err();
    let found: Vec<_> = problems.iter().map(|p| (p.line, p.col, p.what.as_str(), p.fix.as_str())).collect();
    assert_eq!(
        found,
        vec![
            (2, 27, "rule \"tm-change-adds-comment-rust\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-swift\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-python\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-javascript\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-typescript\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-go\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-c\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-comment-cpp\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-doc-comment-rust\" is in both standard@2 and comments@1", "Take only one of the two sets."),
            (2, 27, "rule \"tm-change-adds-doc-comment-swift\" is in both standard@2 and comments@1", "Take only one of the two sets."),
        ]
    );
}

const IDS: [&str; 10] = [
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
fn comments_2_reads_clean_with_the_ten_comment_rules_in_order() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"comments@2\"]\n", Path::new(".")).unwrap();
    assert_eq!(file.rules_in_order().iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), IDS);
}

#[test]
fn comments_2_goes_with_standard_1_and_each_house_version() {
    for other in ["standard@1", "house@1", "house@2"] {
        let text = format!("version = 1\nbaseline = [\"comments@2\", \"{other}\"]\n");
        RuleFile::parse(&text, Path::new(".")).unwrap_or_else(|p| panic!("comments@2 with {other}: {p:?}"));
    }
}

#[test]
fn standard_3_with_comments_2_is_a_problem_for_each_comment_rule() {
    let text = "version = 1\nbaseline = [\"standard@3\", \"comments@2\"]\n";
    let problems = RuleFile::parse(text, Path::new(".")).unwrap_err();
    assert_eq!(problems.len(), IDS.len());
    for (p, id) in problems.iter().zip(IDS) {
        let what = format!("rule \"{id}\" is in both standard@3 and comments@2");
        assert_eq!(
            (p.line, p.col, p.what.as_str(), p.fix.as_str()),
            (2, 27, what.as_str(), "Take only one of the two sets.")
        );
    }
}

#[test]
fn standard_3_reads_clean_with_63_rules() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"standard@3\"]\n", Path::new(".")).unwrap();
    assert_eq!(file.rules_in_order().len(), 63);
}
