use super::{completed_findings, group_silenced, ruff_merge_of, rule_settings_file, SettingsSilenced, SilencerSource};
use crate::host::Host;
use crate::rule_folder::rule_folder;
use crate::types::CheckedRules;
use rules::{Engine, Finding, RelPath, Rule, RuleFile};
use std::path::{Path, PathBuf};

pub(crate) fn silenced_by_settings_with(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
    host: &Host,
) -> Result<Vec<SettingsSilenced>, String> {
    let folder = rule_folder(file, repo, host.ports.files)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let top = host.ports.files.resolve_dir(repo).unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, Some(&folder), &top, host.ports.files);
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
