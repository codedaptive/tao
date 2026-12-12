use engines::Availability;
use std::path::Path;

pub(crate) fn rule_availability_at(rule: &rules::Rule, folder: &Path) -> Availability {
    match std::fs::canonicalize(folder) {
        Ok(canonical) => engines::rule_availability_in(rule, &canonical),
        Err(e) => Availability::NotAvailable {
            why: format!("cannot resolve the rule file's folder {}: {e}", folder.display()),
        },
    }
}
