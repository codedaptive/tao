// codechi:test zut
use crate::{Exception, RuleFile};

#[test]
fn has_exception() {
    let entry = |reason| Exception::new("r", "a", reason, "team");
    let empty = RuleFile::new(".".into());
    let mut file = empty.clone();
    file.exceptions.push(entry("legacy"));
    for (label, rules, reason, expected) in [
        ("equal", &file, "legacy", true),
        ("different reason", &file, "generated", false),
        ("empty", &empty, "legacy", false),
    ] {
        assert_eq!(rules.has_exception(&entry(reason)), expected, "{label}");
    }
}
