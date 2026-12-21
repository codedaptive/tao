// codechi:test zut
use crate::{RuleFile, Severity};
use std::path::Path;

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
fn standard_4_reads_with_comment_warnings_and_other_severities_unchanged() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"standard@4\"]\n", Path::new(".")).unwrap();
    let previous = RuleFile::parse("version = 1\nbaseline = [\"standard@3\"]\n", Path::new(".")).unwrap();
    let rules = file.rules_in_order();
    assert_eq!(rules.len(), 63);
    for id in IDS {
        let rule = rules.iter().find(|rule| rule.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(rule.severity, Severity::Warning, "{id}");
    }
    let other_rules: Vec<_> = previous.rules_in_order().into_iter().filter(|rule| !IDS.contains(&rule.id.as_str())).collect();
    assert_eq!(other_rules.len(), 53);
    for previous_rule in other_rules {
        let rule = rules.iter().find(|rule| rule.id == previous_rule.id).unwrap_or_else(|| panic!("missing {}", previous_rule.id));
        assert_eq!(rule.severity, previous_rule.severity, "{}", rule.id);
    }
}

#[test]
fn comments_3_reads_with_the_ten_comment_warnings_in_order() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"comments@3\"]\n", Path::new(".")).unwrap();
    let rules = file.rules_in_order();
    assert_eq!(rules.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), IDS);
    for rule in rules {
        assert_eq!(rule.severity, Severity::Warning, "{}", rule.id);
    }
}

#[test]
fn standard_4_with_comments_3_is_a_problem_for_each_comment_rule() {
    let text = "version = 1\nbaseline = [\"standard@4\", \"comments@3\"]\n";
    let problems = RuleFile::parse(text, Path::new(".")).unwrap_err();
    assert_eq!(problems.len(), IDS.len());
    for (problem, id) in problems.iter().zip(IDS) {
        let what = format!("rule \"{id}\" is in both standard@4 and comments@3");
        assert_eq!(
            (problem.line, problem.col, problem.what.as_str(), problem.fix.as_str()),
            (2, 27, what.as_str(), "Take only one of the two sets.")
        );
    }
}
