use crate::covers::covers;
use rules::RelPath;

pub(crate) fn link_plan(ignored: &[String], nested: &[String], holds: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut plan: Vec<String> = Vec::new();
    for entry in ignored.iter().chain(nested) {
        let entry = entry.strip_suffix('/').unwrap_or(entry);
        let path = RelPath::new(entry);
        if entry.is_empty() || holds(entry) || plan.iter().any(|planned| covers(&RelPath::new(planned), &path)) {
            continue;
        }
        plan.push(entry.to_string());
    }
    plan
}
