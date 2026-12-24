// codechi:test zut

use super::param_loosenings::param_loosenings;
use super::{Loosening, LooseningKind};
use crate::{Engine, Rule};

fn rule(engine: Engine, params: &str) -> Rule {
    Rule { params: toml::from_str(params).unwrap(), ..Rule::new("r1", engine, "E1") }
}

fn found(kind: LooseningKind, before: Option<&str>, after: Option<&str>) -> Loosening {
    Loosening { kind, about: "r1".to_string(), before: before.map(String::from), after: after.map(String::from) }
}

fn raised(before: &str, after: &str) -> Loosening {
    found(LooseningKind::ThresholdRaised, Some(before), Some(after))
}

fn changed(before: Option<&str>, after: Option<&str>) -> Loosening {
    found(LooseningKind::ParamsChanged, before, after)
}

fn allowed(lint: &str) -> Loosening {
    found(LooseningKind::AllowAdded, None, Some(lint))
}

#[test]
fn params_loosened_or_changed_are_found() {
    use Engine::{Clippy, Ruff};
    let rows = [
        ("mixed clippy allow", Clippy, "", r#"allow = ["a", 1]"#, vec![changed(None, Some(r#"allow = ["a", 1]"#))]),
        ("max_complexity raised", Ruff, "max_complexity = 10", "max_complexity = 12", vec![raised("max_complexity = 10", "max_complexity = 12")]),
        ("max_lines raised", Ruff, "max_lines = 100", "max_lines = 150", vec![raised("max_lines = 100", "max_lines = 150")]),
        ("max_nesting raised", Ruff, "max_nesting = 3", "max_nesting = 4", vec![raised("max_nesting = 3", "max_nesting = 4")]),
        ("max_ratio raised (float)", Ruff, "max_ratio = 0.5", "max_ratio = 0.75", vec![raised("max_ratio = 0.5", "max_ratio = 0.75")]),
        ("floor raised (float)", Ruff, "floor = 1.5", "floor = 2.5", vec![raised("floor = 1.5", "floor = 2.5")]),
        ("integer raised to float", Ruff, "max_lines = 100", "max_lines = 120.5", vec![raised("max_lines = 100", "max_lines = 120.5")]),
        ("lowered", Ruff, "max_lines = 100", "max_lines = 80", vec![]),
        ("equal as integer and float", Ruff, "max_lines = 100", "max_lines = 100.0", vec![]),
        ("threshold removed", Ruff, "max_lines = 100", "", vec![changed(Some("max_lines = 100"), None)]),
        ("threshold added", Ruff, "", "max_lines = 100", vec![changed(None, Some("max_lines = 100"))]),
        ("threshold not a number", Ruff, "max_lines = 100", "max_lines = \"100\"", vec![changed(Some("max_lines = 100"), Some("max_lines = \"100\""))]),
        ("key added", Ruff, "", "style = \"strict\"", vec![changed(None, Some("style = \"strict\""))]),
        ("key removed", Ruff, "style = \"strict\"", "", vec![changed(Some("style = \"strict\""), None)]),
        ("value changed", Ruff, "style = \"strict\"", "style = \"loose\"", vec![changed(Some("style = \"strict\""), Some("style = \"loose\""))]),
        ("allow added on clippy", Clippy, "allow = [\"a\"]", "allow = [\"b\", \"a\", \"c\"]", vec![allowed("b"), allowed("c")]),
        ("allow given on clippy", Clippy, "", "allow = [\"x\"]", vec![allowed("x")]),
        ("allow removed on clippy", Clippy, "allow = [\"a\", \"b\"]", "allow = [\"a\"]", vec![]),
        ("clippy allow not a list", Clippy, "", "allow = \"x\"", vec![changed(None, Some("allow = \"x\""))]),
        ("allow added on ruff", Ruff, "allow = [\"a\"]", "allow = [\"a\", \"b\"]", vec![changed(Some("allow = [\"a\"]"), Some("allow = [\"a\", \"b\"]"))]),
        ("identical value kept", Ruff, "style = \"strict\"", "style = \"strict\"", vec![]),
        ("allow removed entirely", Clippy, "allow = [\"a\"]", "", vec![]),
        ("malformed clippy allow before", Clippy, "allow = \"x\"", "allow = [\"a\"]", vec![changed(Some("allow = \"x\""), Some("allow = [\"a\"]"))]),
        ("threshold raised to inf", Ruff, "max_lines = 100", "max_lines = inf", vec![raised("max_lines = 100", "max_lines = inf")]),
        ("threshold NaN before", Ruff, "max_lines = nan", "max_lines = 100", vec![changed(Some("max_lines = nan"), Some("max_lines = 100"))]),
        ("threshold NaN after", Ruff, "max_lines = 100", "max_lines = nan", vec![changed(Some("max_lines = 100"), Some("max_lines = nan"))]),
        ("threshold NaN kept", Ruff, "max_lines = nan", "max_lines = nan", vec![]),
        ("no params", Ruff, "", "", vec![]),
        (
            "keys in name order",
            Ruff,
            "zeta = 1\nmax_lines = 100",
            "zeta = 2\nmax_lines = 200\nalpha = true",
            vec![changed(None, Some("alpha = true")), raised("max_lines = 100", "max_lines = 200"), changed(Some("zeta = 1"), Some("zeta = 2"))],
        ),
    ];
    for (case, engine, base, now, expected) in rows {
        let mut got = Vec::new();
        param_loosenings(&rule(engine, base), &rule(engine, now), &mut got);
        assert_eq!(got, expected, "{case}");
    }
}
