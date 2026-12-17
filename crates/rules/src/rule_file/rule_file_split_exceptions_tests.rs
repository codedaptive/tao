// codechi:test zut
use crate::{Date, Exception, RuleFile};

#[test]
fn split_exceptions() {
    let day = |d| Date::new(2026, 5, d).unwrap();
    let dated = |expires| Exception { expires, ..Exception::new("r", "a", "legacy", "team") };
    let mut mixed = RuleFile::new(".".into());
    mixed.exceptions = vec![dated(Some(day(2))), dated(Some(day(4))), dated(None), dated(Some(day(1))), dated(Some(day(3)))];
    let e = &mixed.exceptions;
    let empty = RuleFile::new(".".into());
    for (label, file, active, expired) in [
        ("mixed in file order", &mixed, vec![&e[1], &e[2], &e[4]], vec![(&e[0], day(2)), (&e[3], day(1))]),
        ("empty", &empty, vec![], vec![]),
    ] {
        assert_eq!(file.split_exceptions(day(3)), (active, expired), "{label}");
    }
}
