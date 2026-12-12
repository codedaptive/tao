use super::split_exceptions::split_exceptions;
use serde_json::{json, Map, Value};
use std::path::Path;

pub fn rules_json(
    file: &Path,
    rf: &rules::RuleFile,
    availability: &dyn Fn(&rules::Rule) -> engines::Availability,
    day: rules::Date,
    not_applicable: &[report::NotApplicable],
) -> Value {
    let rules: Vec<Value> = rf
        .rules
        .iter()
        .map(|r| {
            let why = match availability(r) {
                engines::Availability::Available => None,
                engines::Availability::NotAvailable { why } => Some(why),
            };
            json!({
                "id": r.id,
                "engine": r.engine,
                "kind": r.kind,
                "severity": r.severity,
                "check": r.check,
                "paths": r.paths,
                "exclude": r.exclude,
                "kits": r.kits,
                "outside_kits": r.outside_kits,
                "available": why.is_none(),
                "why": why,
                "from_project_settings": r.id == engines::ruff::RUFF_PROJECT,
            })
        })
        .collect();
    let (in_force, expired_list) = split_exceptions(rf, day);
    let exceptions: Vec<Value> = in_force.into_iter().map(|e| Value::Object(exception_fields(e))).collect();
    let expired: Vec<Value> = expired_list.into_iter().map(expired_json).collect();
    json!({
        "rule_file": file.display().to_string(),
        "rules": rules,
        "exceptions_in_force": exceptions.len(),
        "exceptions": exceptions,
        "exceptions_expired": expired.len(),
        "expired": expired,
        "rules_not_applicable": not_applicable.len(),
        "not_applicable": not_applicable,
    })
}

/// An expired exception: `exception_fields` with its `expires` date as "YYYY-MM-DD" added.
fn expired_json((e, expires): (&rules::Exception, rules::Date)) -> Value {
    let mut object = exception_fields(e);
    object.insert("expires".to_string(), json!(expires.to_string()));
    Value::Object(object)
}

/// One exception's fields: `rule`, `path`, `reason` and `approved`, and `what` only when it names one.
fn exception_fields(e: &rules::Exception) -> Map<String, Value> {
    let mut object = Map::new();
    object.insert("rule".to_string(), json!(e.rule));
    object.insert("path".to_string(), json!(e.path.as_str()));
    if let Some(what) = &e.what {
        object.insert("what".to_string(), json!(what));
    }
    object.insert("reason".to_string(), json!(e.reason));
    object.insert("approved".to_string(), json!(e.approved));
    object
}
