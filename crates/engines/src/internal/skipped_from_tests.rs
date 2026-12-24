// codechi:test zut
use super::skipped_from::skipped_from;
use crate::Skipped;
use rules::{Engine, RelPath, RuleFile};
use std::path::Path;

#[test]
fn skipped_paths_keep_input_order_within_rule_and_only() {
    let entry = |path: &str| Skipped {
        rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new(path), why: "SC1009".into(),
    };
    for (paths, only, expected) in [
        ("", vec![], vec![entry("src/z.sh"), entry("bin/a.sh")]),
        ("paths = [\"src/**\"]", vec![], vec![entry("src/z.sh")]),
        ("", vec![RelPath::new("bin")], vec![entry("bin/a.sh")]),
        ("paths = [\"src/**\"]", vec![RelPath::new("bin")], vec![]),
        ("paths = [\"src/**\"]", vec![RelPath::new("src")], vec![entry("src/z.sh")]),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"shellcheck\"\ncheck = \"SC2086\"\nfix = \"f\"\n{paths}\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        let got = skipped_from(&file.rules[0], vec![entry("src/z.sh"), entry("bin/a.sh")], &only);
        assert_eq!(got, expected, "{paths}, only {only:?}");
    }
}
