// codechi:test zit
use crate::{RuleFile, Severity};
use std::path::Path;

const IDS: [&str; 8] = [
    "tm-paths-hardcoded-rust",
    "tm-paths-hardcoded-swift",
    "tm-paths-hardcoded-python",
    "tm-paths-hardcoded-javascript",
    "tm-paths-hardcoded-typescript",
    "tm-paths-hardcoded-go",
    "tm-paths-hardcoded-c",
    "tm-paths-hardcoded-cpp",
];

#[test]
fn paths_1_reads_with_the_eight_warning_rules_in_order() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"paths@1\"]\n", Path::new(".")).unwrap();
    let rules = file.rules_in_order();
    assert_eq!(rules.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), IDS);
    for rule in rules {
        assert_eq!(rule.severity, Severity::Warning, "{}", rule.id);
    }
}

#[test]
fn standard_3_with_paths_1_reads_with_71_rules() {
    let file = RuleFile::parse("version = 1\nbaseline = [\"standard@3\", \"paths@1\"]\n", Path::new(".")).unwrap();
    let rules = file.rules_in_order();
    assert_eq!(rules.len(), 71);
    assert_eq!(rules[63..].iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), IDS);
}
