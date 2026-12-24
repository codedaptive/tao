// codechi:test zut

use super::{Loosening, LooseningKind};

#[test]
fn before_and_after_serialize_only_when_present() {
    let rows = [
        (
            "both present",
            Loosening {
                kind: LooseningKind::SetOlder,
                about: "standard".to_string(),
                before: Some("2".to_string()),
                after: Some("1".to_string()),
            },
            "kind = \"set_older\"\nabout = \"standard\"\nbefore = \"2\"\nafter = \"1\"\n",
        ),
        (
            "before only",
            Loosening {
                kind: LooseningKind::ApprovalsWeakened,
                about: "approvals".to_string(),
                before: Some("author".to_string()),
                after: None,
            },
            "kind = \"approvals_weakened\"\nabout = \"approvals\"\nbefore = \"author\"\n",
        ),
        (
            "after only",
            Loosening {
                kind: LooseningKind::AllowAdded,
                about: "r1".to_string(),
                before: None,
                after: Some("x".to_string()),
            },
            "kind = \"allow_added\"\nabout = \"r1\"\nafter = \"x\"\n",
        ),
        (
            "neither present",
            Loosening { kind: LooseningKind::RuleGone, about: "r1".to_string(), before: None, after: None },
            "kind = \"rule_gone\"\nabout = \"r1\"\n",
        ),
    ];
    for (case, loosening, text) in rows {
        assert_eq!(toml::to_string(&loosening).unwrap(), text, "{case}");
    }
}
