//! `silenced_of`: which silencer took out each missing hit, counted per silencer entry and rule.

use super::{SettingsSilenced, SilencedHit, Silencer};
use crate::ruff::ruff_selects;
use rules::RelPath;
use std::path::Path;

/// One `SettingsSilenced` per (silencer, rule) that took out at least one of `missing`. Each hit goes to the first
/// silencer that covers it: `project` in order then `tao` in order when the hit is on the project's side, else `tao`
/// only. An ignore-type silencer (no glob) covers a code its selector selects (`ruff_selects`); a per-file one covers
/// it when one of its selectors selects the code and `glob_matches` says its glob matches the hit's path, asked only
/// then, as each answer may cost a ruff run. A hit no silencer covers is not counted: ruff's own resolution took it
/// out, and nothing is guessed. Entries are in the silencers' order (`project`'s, then `tao`'s), and within one
/// silencer in the order of each rule's first hit. `file` is the project silencer's own file, or `rule_file` for a Tao
/// silencer, which has none; `entry` is the glob, or the ignore-type silencer's one selector.
pub(crate) fn silenced_of(
    missing: &[SilencedHit],
    project: &[Silencer],
    tao: &[Silencer],
    rule_file: &Path,
    glob_matches: &mut dyn FnMut(&Silencer, &RelPath) -> bool,
) -> Vec<SettingsSilenced> {
    // (the silencer's place in project then tao, the rule, its count), in first-hit order.
    let mut counts: Vec<(usize, &str, usize)> = Vec::new();
    for hit in missing {
        let skip = if hit.project_side { 0 } else { project.len() };
        let covering = project.iter().chain(tao).enumerate().skip(skip).find(|(_, silencer)| {
            silencer.selectors.iter().any(|selector| ruff_selects(selector, &hit.code))
                && silencer.glob.as_ref().is_none_or(|_| glob_matches(silencer, &hit.path))
        });
        let Some((at, _)) = covering else { continue };
        match counts.iter_mut().find(|(seen, rule, _)| *seen == at && *rule == hit.rule) {
            Some((_, _, count)) => *count += 1,
            None => counts.push((at, &hit.rule, 1)),
        }
    }
    counts.sort_by_key(|(at, _, _)| *at);
    let silencers: Vec<&Silencer> = project.iter().chain(tao).collect();
    counts
        .into_iter()
        .map(|(at, rule, silenced)| {
            let silencer = silencers[at];
            SettingsSilenced {
                source: silencer.source,
                file: silencer.file.clone().unwrap_or_else(|| rule_file.to_path_buf()),
                setting: silencer.setting.clone(),
                entry: silencer.glob.clone().unwrap_or_else(|| silencer.selectors.join(",")),
                rule: rule.to_string(),
                silenced,
            }
        })
        .collect()
}
