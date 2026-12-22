// codechi:test rit
//! Unit test for sets_dir_threshold.rs: only a threshold reaching its engine by `Reach::Dir` counts.

use crate::sets_dir_threshold::sets_dir_threshold;
use rules::RuleFile;
use std::path::Path;

#[test]
fn sets_dir_threshold_is_true_only_for_a_dir_reach_threshold_the_rule_names() {
    let cases = [
        ("clippy", "clippy::excessive_nesting", "params = { max_nesting = 3 }\n", true),
        ("clippy", "clippy::bool_comparison", "params = { allow = [\"clippy::needless_return\"] }\n", false),
        ("clippy", "clippy::bool_comparison", "", false),
        ("swiftlint", "file_length", "params = { max_lines = 400 }\n", false),
        ("ruff", "C901", "params = { max_complexity = 10 }\n", false),
    ];
    for (engine, check, extra, want) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        assert_eq!(sets_dir_threshold(rule), want, "{engine} {check} {extra:?}");
    }
}
