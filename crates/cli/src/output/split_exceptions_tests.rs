// codechi:test zut
use super::split_exceptions::split_exceptions;
use rules::{Date, RuleFile};
use std::path::Path;

const EXCEPTIONS: [(&str, &str); 6] = [
    ("f.rs", "2026-11-21"),
    ("b.rs", "2026-06-01"),
    ("d.rs", "2099-12-31"),
    ("a.rs", "2026-11-20"),
    ("e.rs", "2026-12-01"),
    ("c.rs", "2026-01-02"),
];

fn rule_file() -> RuleFile {
    let mut text = String::from("version = 1\n[[rule]]\nid = \"r\"\nengine = \"clippy\"\ncheck = \"c\"\nfix = \"f\"\n");
    for (path, expires) in EXCEPTIONS {
        text.push_str(&format!("[[exception]]\nrule = \"r\"\npath = \"{path}\"\nreason = \"x\"\napproved = \"bob\"\nexpires = \"{expires}\"\n"));
    }
    RuleFile::parse(&text, Path::new(".")).unwrap()
}

#[test]
fn in_force_and_expired_on_the_day_in_file_order() {
    let mut undated = rule_file();
    undated.exceptions.truncate(1);
    undated.exceptions[0].expires = None;
    for (label, file, expected) in [("empty", RuleFile::new(".".into()), 0), ("undated", undated, 1)] {
        let (active, past) = split_exceptions(&file, Date::new(2026, 11, 22).unwrap());
        assert_eq!((active.len(), past.len()), (expected, 0), "{label}");
    }
    let rf = rule_file();
    let (in_force, expired) = split_exceptions(&rf, Date::new(2026, 11, 21).unwrap());
    let in_force: Vec<String> = in_force.iter().map(|e| e.path.as_str().to_string()).collect();
    let expired: Vec<(String, String)> =
        expired.iter().map(|(e, date)| (e.path.as_str().to_string(), date.to_string())).collect();
    assert_eq!(in_force, ["f.rs", "d.rs", "e.rs"]);
    assert_eq!(
        expired,
        [
            ("b.rs".to_string(), "2026-06-01".to_string()),
            ("a.rs".to_string(), "2026-11-20".to_string()),
            ("c.rs".to_string(), "2026-01-02".to_string()),
        ]
    );
}
