use rules::Rule;
use serde_json::{json, Map, Value};

pub(crate) fn rule_params(rule: &Rule) -> Map<String, Value> {
    rule.params.iter().map(|(name, value)| (name.clone(), json!(value))).collect()
}
