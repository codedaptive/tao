use super::{completed_findings, group_silenced, ruff_merge_of, rule_settings_file, SettingsSilenced, SilencerSource};
use crate::host::Host;
use crate::rule_folder_or_why::rule_folder_or_why;
use crate::types::CheckedRules;
use crate::worker_launch::worker_launch;
use ports::Cmd;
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
    let folder = rule_folder_or_why(file, repo, host.ports.files)?;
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
    let run = |cmd: &Cmd| {
        if host.ports.jobs.is_none() {
            return (host.run)(cmd);
        }
        let mut cmd = cmd.clone();
        let launch = worker_launch(host, Engine::Ruff, &mut cmd);
        launch(&cmd)
    };
    let comparisons = Host { run: &run, ..*host };
    let mut silenced = Vec::new();
    for (path, rules) in &groups {
        silenced.extend(group_silenced(path.as_deref(), rules, &folder, only, &merge, rule_file, &comparisons)?);
    }
    silenced.sort_by_key(|entry| entry.source == SilencerSource::Tao);
    Ok(silenced)
}
