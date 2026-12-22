// codechi:test zit
//! Unit tests for rule_loosening.rs: the rule's id becomes `about`; kind, before and after are kept.

use super::rule_loosening::rule_loosening;
use super::{Loosening, LooseningKind};
use crate::{Engine, Rule};

#[test]
fn the_rule_id_is_about() {
    let rows = [(
        "severity lowered",
        rule_loosening(
            LooseningKind::SeverityLowered,
            &Rule::new("r7", Engine::Ruff, "E1"),
            Some("error".to_string()),
            Some("watch".to_string()),
        ),
        Loosening {
            kind: LooseningKind::SeverityLowered,
            about: "r7".to_string(),
            before: Some("error".to_string()),
            after: Some("watch".to_string()),
        },
    )];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
}
