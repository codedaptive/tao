use super::override_entry::OverrideEntry;
use super::override_owner::override_owner;
use super::scope_or_problem::scope_or_problem;
use crate::{Problem, Rule, Scope};

pub(crate) fn apply_override(text: &str, mut rule: Rule, o: &OverrideEntry, out: &mut Vec<Problem>) -> Option<Rule> {
    if o.off {
        return None;
    }
    if let Some(severity) = o.severity {
        rule.severity = severity;
    }
    if let Some(paths) = &o.paths {
        rule.paths = paths.clone();
    }
    if let Some(exclude) = &o.exclude {
        rule.exclude = exclude.clone();
    }
    if let Some(v) = &o.library {
        rule.library = Some(v.clone());
    }
    if let Some(v) = &o.sample {
        rule.sample = Some(v.clone());
    }
    for (key, value) in o.params.iter().flatten() {
        rule.params.insert(key.clone(), value.clone());
    }
    if o.paths.is_some() || o.exclude.is_some() {
        let built = Scope::build(&rule.paths, &rule.exclude, None);
        rule.scope = scope_or_problem(
            built,
            text,
            o.at,
            |e| format!("{}: {e}", override_owner(Some(&o.rule))),
            "Correct the override's globs.",
            out,
        )?;
    }
    Some(rule)
}
