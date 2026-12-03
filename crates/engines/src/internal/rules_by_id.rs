//! `rules_by_id`: a rule file cut to the rules a list of ids names.

use rules::RuleFile;

/// A clone of `file` whose `rules` keep only those whose id is in `ids`, in rule-file order, every other field as it
/// is; and the ids no rule of `file.rules` holds, in the given order, each once.
pub(crate) fn rules_by_id(file: &RuleFile, ids: &[String]) -> (RuleFile, Vec<String>) {
    let mut kept = file.clone();
    kept.rules.retain(|rule| ids.contains(&rule.id));
    let mut unknown: Vec<String> = Vec::new();
    for id in ids {
        if !file.rules.iter().any(|rule| &rule.id == id) && !unknown.contains(id) {
            unknown.push(id.clone());
        }
    }
    (kept, unknown)
}
