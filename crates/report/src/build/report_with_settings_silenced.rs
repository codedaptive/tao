//! `Report::with_settings_silenced`: the report with the engine settings' silencers counted.

use super::watch_ids;
use crate::exceptions::silenced_by_rule;
use crate::{Report, SettingsSilencer};
use rules::RuleFile;

impl Report {
    /// The report with `entries` as its `settings_silenced` (SPEC-engine-settings, "What the settings silenced is
    /// counted"); `rules` is the rule file the report was built from. An entry that silenced nothing is neither listed
    /// nor counted; the rest are listed in the given order and each counts once in `exceptions_in_force`. Each listed
    /// entry's `silenced` is added to its rule's `record` entry (a rule with none changes no record), and, unless its
    /// rule is a watch rule, to `counts.silenced` and that rule's `silenced_by_rule`. The list replaces the one the
    /// report held: that list's contributions are taken back first, so handing the same list in twice equals once.
    /// Everything else is unchanged. Pure.
    pub fn with_settings_silenced(mut self, rules: &RuleFile, entries: Vec<SettingsSilencer>) -> Report {
        let listed: Vec<SettingsSilencer> = entries.into_iter().filter(|entry| entry.silenced > 0).collect();
        let replaced = std::mem::take(&mut self.settings_silenced);
        for old in &replaced {
            change_record(&mut self, old, |n, by| n.saturating_sub(by));
        }
        for new in &listed {
            change_record(&mut self, new, |n, by| n + by);
        }
        let watch = watch_ids(rules);
        let counted: Vec<SettingsSilencer> =
            listed.iter().filter(|entry| !watch.contains(&entry.rule.as_str())).cloned().collect();
        self.exceptions_in_force =
            self.exceptions_in_force.saturating_sub(replaced.len()) + listed.len();
        self.counts.silenced = self.silenced.len() + counted.iter().map(|entry| entry.silenced).sum::<usize>();
        self.silenced_by_rule = silenced_by_rule(rules, &self.silenced, &counted);
        self.settings_silenced = listed;
        self
    }
}

/// Applies `change` with the entry's `silenced` to the record entry of the entry's rule, if the record has one.
fn change_record(report: &mut Report, entry: &SettingsSilencer, change: fn(usize, usize) -> usize) {
    if let Some(record) = report.record.iter_mut().find(|record| record.rule == entry.rule) {
        record.silenced = change(record.silenced, entry.silenced);
    }
}
