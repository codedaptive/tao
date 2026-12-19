// codechi:test zut
use crate::{Engine, Exception, Rule, RuleFile};
use std::path::Path;

#[test]
fn without_exceptions() {
    let entry = |path| Exception::new("r", path, "legacy", "team");
    let mut file = RuleFile::new("kit".into());
    file.rules.push(Rule::new("r", Engine::Ruff, "E1"));
    let original = vec![entry("b"), entry("a"), entry("c"), entry("a")];
    file.exceptions = original.clone();
    for (label, drop, expected) in [
        ("equal only", vec![entry("a")], vec![entry("b"), entry("c")]),
        ("empty drop", vec![], original.clone()),
    ] {
        let kept = file.without_exceptions(&drop);
        assert_eq!(kept.exceptions, expected, "{label}");
        assert_eq!(kept.folder, Path::new("kit"), "{label}");
        assert_eq!(kept.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["r"], "{label}");
        assert_eq!(file.exceptions, original, "{label}");
    }
}
