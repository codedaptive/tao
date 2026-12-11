//! `silenced_by_rule`: the silenced findings counted by their rule.

use crate::{RuleCount, SettingsSilencer, Silenced};
use rules::RuleFile;

/// How many findings each rule had silenced: one per entry of `silenced`, by the finding's rule id, plus each
/// `settings` entry's `silenced`, by its `rule` (SPEC-engine-settings, "What the settings silenced is counted"); only
/// rules with at least one. Rules come in the rule file's order (a repeated id at its first place), then the ids the
/// rule file does not hold, from either list, in id order, so the counts always add up to `silenced.len()` plus the
/// `settings` entries' sum. The caller passes no watch rule's settings entry: their findings are not counted here.
pub(crate) fn silenced_by_rule(
    rules: &RuleFile,
    silenced: &[Silenced],
    settings: &[SettingsSilencer],
) -> Vec<RuleCount> {
    let mut ids: Vec<&str> = Vec::new();
    for rule in &rules.rules {
        if !ids.contains(&rule.id.as_str()) {
            ids.push(&rule.id);
        }
    }
    let mut unknown: Vec<&str> = silenced
        .iter()
        .map(|one| one.finding.rule.as_str())
        .chain(settings.iter().map(|entry| entry.rule.as_str()))
        .filter(|id| !ids.contains(id))
        .collect();
    unknown.sort_unstable();
    unknown.dedup();
    ids.into_iter()
        .chain(unknown)
        .map(|id| RuleCount {
            rule: id.to_string(),
            count: silenced.iter().filter(|one| one.finding.rule == id).count()
                + settings.iter().filter(|entry| entry.rule == id).map(|entry| entry.silenced).sum::<usize>(),
        })
        .filter(|counted| counted.count > 0)
        .collect()
}
