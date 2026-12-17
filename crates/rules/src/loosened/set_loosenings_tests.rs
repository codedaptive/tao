// codechi:test zut

use super::set_loosenings::set_loosenings;
use super::{Loosening, LooseningKind};
use crate::RuleFile;
use std::path::PathBuf;

fn file(baseline: &[&str]) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.baseline = baseline.iter().map(|entry| entry.to_string()).collect();
    file
}

fn found(kind: LooseningKind, before: &str, after: Option<&str>) -> Loosening {
    Loosening { kind, about: "standard".to_string(), before: Some(before.to_string()), after: after.map(String::from) }
}

#[test]
fn sets_dropped_or_older_are_found() {
    let rows = [
        ("set dropped", file(&["standard@2"]), file(&[]), vec![found(LooseningKind::SetDropped, "2", None)]),
        ("set older", file(&["standard@2"]), file(&["standard@1"]), vec![found(LooseningKind::SetOlder, "2", Some("1"))]),
        ("missing separator", file(&["broken"]), file(&[]), vec![]),
        ("overflow in base", file(&["standard@4294967296"]), file(&["standard@1"]), vec![]),
        ("negative now", file(&["standard@2"]), file(&["standard@-1"]), vec![]),
        (
            "last at sign",
            file(&["team@core@3"]),
            file(&["team@core@1"]),
            vec![Loosening { about: "team@core".into(), ..found(LooseningKind::SetOlder, "3", Some("1")) }],
        ),
        (
            "base order",
            file(&["standard@2", "alpha@4"]),
            file(&["standard@1"]),
            vec![
                found(LooseningKind::SetOlder, "2", Some("1")),
                Loosening { about: "alpha".into(), ..found(LooseningKind::SetDropped, "4", None) },
            ],
        ),
    ];
    for (case, base, now, expected) in rows {
        assert_eq!(set_loosenings(&base, &now), expected, "{case}");
    }
}
