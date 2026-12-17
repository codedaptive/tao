// codechi:test zut
use super::in_scope::in_scope;
use rules::{RelPath, RuleFile};
use std::path::Path;

#[test]
fn rule_and_only_must_both_cover_the_path() {
    let text = r#"version = 1
[[rule]]
id = "r"
engine = "shellcheck"
check = "SC2086"
fix = "f"
paths = ["src/**"]
"#;
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    for (path, only, expected) in [
        ("src/a.sh", vec![], true),
        ("src/a.sh", vec![RelPath::new("bin"), RelPath::new("src")], true),
        ("src/a.sh", vec![RelPath::new("src/b.sh")], false),
        ("bin/a.sh", vec![RelPath::new("bin/a.sh")], false),
    ] {
        assert_eq!(in_scope(&file.rules[0], &RelPath::new(path), &only), expected, "{path} {only:?}");
    }
}
