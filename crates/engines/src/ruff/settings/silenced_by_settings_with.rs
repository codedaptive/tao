//! `silenced_by_settings_with`: what the ruff settings of either side silenced in one check, run through a given host.
//! It reads the settings and writes stripped copies on the disk, so its test is
//! ruff/integration/silenced_by_settings_tests.rs.

use super::{completed_findings, group_silenced, ruff_merge_of, rule_settings_file, SettingsSilenced, SilencerSource};
use crate::host::Host;
use crate::rule_folder::rule_folder;
use crate::types::CheckedRules;
use rules::{Engine, Finding, RelPath, Rule, RuleFile};
use std::path::{Path, PathBuf};

/// What the project's and Tao's ruff silencers took out of the check whose runs are `checked`, made from `file`
/// narrowed to `only` in `repo`; `rule_file` is the rule file's path as the check names it, the `file` of Tao's entries
/// (SPEC-engine-settings `settings_silenced`). The merge is read as the check read it (`ruff_merge_of`, the rule file's
/// folder, the repository's top). The ruff rules whose check run completed (`completed_findings`) are grouped by their
/// settings file S (the rule's config, else the one found, else none), in rule order; a group with no silencer on
/// either side makes no run and adds nothing. The project's selectors reach a silenced run as `ruff-project`'s check:
/// cli adds that rule to `file` before the runs, so its group selects them like any other rule's check. Each other
/// group makes one silenced run (`silenced_cmd`, every check of the group) in S's folder (the rule file's when there
/// is no S), with `--config=` a new stripped copy of S's settings when they hold a silencer, S itself when they hold
/// none. It runs through `ran`, not `check_run`: it is no rule's check run and is not counted. `silenced_of` then
/// attributes each group's missing hits (`missing_of`) to its silencers, a per-file one's glob asked of ruff once per
/// silencer (`glob_paths`, a Tao glob rebased to the run's folder by `rebased_silencer`). Project entries come first,
/// then Tao's, each in group order. The stripped copies are removed before it returns.
///
/// `Err`, and no entries, when a count cannot be trusted: the rule file's folder does not resolve (`cannot resolve the
/// rule file's folder <path>: <err>`); a group's settings did not read (the read error); its stripped copy cannot be
/// written (`cannot make the stripped copy of the ruff settings <S>: <err>`); its silenced run or a glob run stops
/// (`stop_text`) or prints what `coded_hits` cannot read (its why).
pub(crate) fn silenced_by_settings_with(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
    host: &Host,
) -> Result<Vec<SettingsSilenced>, String> {
    let folder = rule_folder(file, repo)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, Some(&folder), &top);
    // Each settings file in first use, with its ruff rules whose check run completed and their findings.
    let mut groups: Vec<(Option<PathBuf>, Vec<(&Rule, &[Finding])>)> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let Some(findings) = completed_findings(checked, &rule.id) else { continue };
        let path = rule_settings_file(rule, &folder, merge.found.as_deref());
        match groups.iter_mut().find(|(seen, _)| *seen == path) {
            Some((_, rules)) => rules.push((rule, findings)),
            None => groups.push((path, vec![(rule, findings)])),
        }
    }
    let mut silenced = Vec::new();
    for (path, rules) in &groups {
        silenced.extend(group_silenced(path.as_deref(), rules, &folder, only, &merge, rule_file, host)?);
    }
    silenced.sort_by_key(|entry| entry.source == SilencerSource::Tao);
    Ok(silenced)
}
