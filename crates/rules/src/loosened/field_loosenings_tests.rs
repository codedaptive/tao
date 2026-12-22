// codechi:test zit
//! Unit tests for field_loosenings.rs, on rules built here: one row per kind, the moves back, unchanged, and the order.

use super::field_loosenings::field_loosenings;
use super::{Loosening, LooseningKind};
use crate::{Engine, Kind, Rule};

fn rule() -> Rule {
    Rule::new("r1", Engine::Ruff, "E1")
}

fn found(kind: LooseningKind, before: Option<&str>, after: Option<&str>) -> Loosening {
    Loosening { kind, about: "r1".to_string(), before: before.map(String::from), after: after.map(String::from) }
}

#[test]
fn fields_changed_are_found() {
    let security = Rule { kind: Kind::Security, ..rule() };
    let with_base = Rule { only_with_base: true, ..rule() };
    let configured = Rule { config: Some("ruff.toml".to_string()), ..rule() };
    let rows = [
        ("check changed", rule(), Rule { check: "E2".to_string(), ..rule() }, vec![found(LooseningKind::CheckChanged, Some("E1"), Some("E2"))]),
        (
            "engine changed",
            rule(),
            Rule { engine: Engine::Pylint, ..rule() },
            vec![found(LooseningKind::EngineChanged, Some("ruff"), Some("pylint"))],
        ),
        ("config added", rule(), configured.clone(), vec![found(LooseningKind::ConfigChanged, None, Some("ruff.toml"))]),
        (
            "config changed",
            configured.clone(),
            Rule { config: Some("loose.toml".to_string()), ..rule() },
            vec![found(LooseningKind::ConfigChanged, Some("ruff.toml"), Some("loose.toml"))],
        ),
        ("config removed", configured, rule(), vec![found(LooseningKind::ConfigChanged, Some("ruff.toml"), None)]),
        ("quality to security", rule(), security.clone(), vec![found(LooseningKind::KindToSecurity, Some("quality"), Some("security"))]),
        ("security to quality", security, rule(), vec![]),
        ("only_with_base added", rule(), with_base.clone(), vec![found(LooseningKind::OnlyWithBaseAdded, None, None)]),
        ("only_with_base removed", with_base, rule(), vec![]),
        ("unchanged", rule(), rule(), vec![]),
        (
            "every field, in order",
            rule(),
            Rule {
                check: "E2".to_string(),
                engine: Engine::Pylint,
                config: Some("c.toml".to_string()),
                kind: Kind::Security,
                only_with_base: true,
                ..rule()
            },
            vec![
                found(LooseningKind::CheckChanged, Some("E1"), Some("E2")),
                found(LooseningKind::EngineChanged, Some("ruff"), Some("pylint")),
                found(LooseningKind::ConfigChanged, None, Some("c.toml")),
                found(LooseningKind::KindToSecurity, Some("quality"), Some("security")),
                found(LooseningKind::OnlyWithBaseAdded, None, None),
            ],
        ),
    ];
    for (case, base, now, expected) in rows {
        let mut got = Vec::new();
        field_loosenings(&base, &now, &mut got);
        assert_eq!(got, expected, "{case}");
    }
}
