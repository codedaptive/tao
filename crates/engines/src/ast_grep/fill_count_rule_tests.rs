// codechi:test zut
use super::fill_count_rule;
use serde_json::json;

#[test]
fn splits_count_before_filling_yaml() {
    let template = "rule: {{names}}";
    for (yaml, params, expected) in [
        (template, json!({"names":"x"}), Ok((false, "rule: x"))),
        (template, json!({"count":"setup-vs-tests","names":"x"}), Ok((true, "rule: x"))),
        (template, json!({"count":"lines"}), Err("param count in r.yml: takes only \"setup-vs-tests\"")),
        (template, json!({}), Err("unknown param {{names}} in r.yml")),
        ("rule: a", json!({"x":"1"}), Err("param x in r.yml: the rule YAML has no {{x}} and no placeholders")),
    ] {
        let result = fill_count_rule(yaml, &params, "r.yml");
        assert_eq!(
            result.as_ref().map(|(mode, text)| (mode.is_some(), text.as_str())).map_err(String::as_str),
            expected,
            "{params}"
        );
    }
}
