// codechi:test zut
use super::baseline_json;
use super::baseline_rule_result::BaselineRuleResult;
use super::case_verdict::CaseVerdict;
use rules::Engine;
use serde_json::json;

fn result(set: &str, rule: &str, engine: Engine, failing: CaseVerdict, passing: CaseVerdict) -> BaselineRuleResult {
    BaselineRuleResult { set: set.to_string(), rule: rule.to_string(), engine, failing, passing }
}

#[test]
fn baseline_json_escapes_control_characters() {
    for (control, input, raw, escaped) in [
        ("esc", "a\u{1b}b", '\u{1b}', r"\u001b"),
        ("nul", "a\0b", '\0', r"\u0000"),
        ("cr", "a\rb", '\r', r"\r"),
    ] {
        for field in ["set", "rule", "why", "not_available why", "not_applicable why"] {
            let case = format!("{control} in {field}");
            let item = result(
                if field == "set" { input } else { "set" },
                if field == "rule" { input } else { "rule" },
                Engine::Ruff,
                match field {
                    "not_available why" => CaseVerdict::NotAvailable { why: input.to_string(), cause: None },
                    "not_applicable why" => CaseVerdict::NotApplicable { why: input.to_string() },
                    _ => CaseVerdict::Broken { why: if field == "why" { input } else { "why" }.to_string() },
                },
                CaseVerdict::Holds,
            );
            let text = baseline_json(&[item]).to_string();
            assert!(text.contains(escaped), "{case}: {text:?}");
            assert!(!text.contains(raw), "{case}: {text:?}");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{case}: {error}"));
            let actual = if field == "set" || field == "rule" {
                &parsed["rules"][0][field]
            } else {
                &parsed["rules"][0]["failing"]["why"]
            };
            assert_eq!(actual, input, "{case}");
        }
    }
}

#[test]
fn baseline_json_object() {
    let mixed = vec![
        result("standard@1", "tm-zeta", Engine::Ruff, CaseVerdict::Holds, CaseVerdict::Holds),
        result(
            "house@1",
            "tm-alpha",
            Engine::AstGrep,
            CaseVerdict::Broken { why: "gave no finding".to_string() },
            CaseVerdict::Holds,
        ),
        result(
            "house@1",
            "tm-mid",
            Engine::SwiftLint,
            CaseVerdict::Holds,
            CaseVerdict::NotAvailable {
                why: "swiftlint not found on PATH".to_string(),
                cause: Some(engines::NotAvailableCause::EngineNotOnPath),
            },
        ),
        result(
            "house@1",
            "tm-gamma",
            Engine::Ruff,
            CaseVerdict::NotApplicable { why: "params not given".to_string() },
            CaseVerdict::NotApplicable { why: "params not given".to_string() },
        ),
    ];
    let rows = [
        (
            "no rules",
            vec![],
            json!({
                "rules": [],
                "counts": {"rules": 0, "holds": 0, "broken": 0, "not_available": 0, "not_applicable": 0},
            }),
        ),
        (
            "mixed, in the order given",
            mixed,
            json!({
                "rules": [
                    {"set": "standard@1", "rule": "tm-zeta", "engine": "ruff", "result": "holds",
                     "failing": {"result": "holds", "why": null}, "passing": {"result": "holds", "why": null}},
                    {"set": "house@1", "rule": "tm-alpha", "engine": "ast-grep", "result": "broken",
                     "failing": {"result": "broken", "why": "gave no finding"},
                     "passing": {"result": "holds", "why": null}},
                    {"set": "house@1", "rule": "tm-mid", "engine": "swiftlint", "result": "not_available",
                     "failing": {"result": "holds", "why": null},
                     "passing": {"result": "not_available", "why": "swiftlint not found on PATH"}},
                    {"set": "house@1", "rule": "tm-gamma", "engine": "ruff", "result": "not_applicable",
                     "failing": {"result": "not_applicable", "why": "params not given"},
                     "passing": {"result": "not_applicable", "why": "params not given"}},
                ],
                "counts": {"rules": 4, "holds": 1, "broken": 1, "not_available": 1, "not_applicable": 1},
            }),
        ),
    ];
    for (name, results, expected) in rows {
        assert_eq!(baseline_json(&results), expected, "{name}");
    }
}
