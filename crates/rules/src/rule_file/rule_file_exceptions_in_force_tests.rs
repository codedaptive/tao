// codechi:test zut
use crate::{Date, Exception, RuleFile};

#[test]
fn exceptions_in_force() {
    let mut file = RuleFile::new(".".into());
    let open = Exception::new("r", "a", "legacy", "team");
    file.exceptions = vec![Exception { expires: Date::new(2026, 5, 2), ..open.clone() }, open];
    let empty = RuleFile::new(".".into());
    for (label, rules, day, expected) in [
        ("before", &file, 1, 2),
        ("on", &file, 2, 2),
        ("after, undated remains", &file, 3, 1),
        ("empty", &empty, 2, 0),
    ] {
        assert_eq!(rules.exceptions_in_force(Date::new(2026, 5, day).unwrap()), expected, "{label}");
    }
}
