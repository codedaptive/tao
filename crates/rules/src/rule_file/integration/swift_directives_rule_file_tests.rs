// codechi:test zit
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
fn swift_directives_sets_parse_with_comment_severity_and_both_directives() {
    let new = r"regex: '\A(//|/\*)\s*((swiftlint|swiftformat):|swift-tools-version:|swift-format-ignore|codechi:test\b)'";
    let old = r"regex: '\A(//|/\*)\s*((swiftlint|swiftformat):|codechi:test\b)'";
    for (set, count, severity) in [
        ("standard@5", 63, Severity::Error),
        ("standard@6", 63, Severity::Warning),
        ("comments@4", 10, Severity::Error),
        ("comments@5", 10, Severity::Warning),
    ] {
        let text = format!("version = 1\nbaseline = [\"{set}\"]\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap_or_else(|p| panic!("{set}: {p:?}"));
        let rules = file.rules_in_order();
        assert_eq!(rules.len(), count, "{set}");
        let comments: Vec<_> = rules.iter().filter(|rule| IDS.contains(&rule.id.as_str())).collect();
        assert_eq!(comments.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), IDS, "{set}");
        for rule in comments {
            assert_eq!(rule.severity, severity, "{set}: {}", rule.id);
        }
        let swift = rules.iter().find(|rule| rule.id == "tm-change-adds-comment-swift").unwrap();
        let yaml = swift.embedded_yaml().unwrap();
        assert_eq!(yaml.lines().filter(|line| line.trim() == new).count(), 2, "{set}");
        assert_eq!(yaml.lines().filter(|line| line.trim() == old).count(), 0, "{set}");
    }
}

#[test]
fn swift_directives_standard_and_comments_pairs_report_each_duplicate() {
    for (standard, comments) in [
        ("standard@5", "comments@4"),
        ("standard@5", "comments@5"),
        ("standard@6", "comments@4"),
        ("standard@6", "comments@5"),
    ] {
        let text = format!("version = 1\nbaseline = [\"{standard}\", \"{comments}\"]\n");
        let problems = RuleFile::parse(&text, Path::new(".")).unwrap_err();
        assert_eq!(problems.len(), 10, "{standard} {comments}");
        for (problem, id) in problems.iter().zip(IDS) {
            let what = format!("rule \"{id}\" is in both {standard} and {comments}");
            assert_eq!(
                (problem.line, problem.col, problem.what.as_str(), problem.fix.as_str()),
                (2, 27, what.as_str(), "Take only one of the two sets.")
            );
        }
    }
}
