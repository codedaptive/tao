//! `ruff_merge_of`: the merge of a rule file's ruff rules with the project's ruff settings, read from the disk. It
//! reads and writes real files, so its test is ruff/integration/ruff_merge_of_tests.rs.

use super::{project_settings_of, ruff_settings_file, tao_silencers, RuffMerge, StrippedCopy, RUFF_PROJECT};
use rules::{Engine, RuleFile, SettingsWin};
use std::path::{Path, PathBuf};

/// What `merged_cmd` needs for each ruff rule of `file`, read once per check. `folder` is the rule file's canonical
/// folder (None when it did not resolve: then nothing is found and no settings are read) and `top` the repository's
/// top, above which no settings file is looked for. `found` is `ruff_settings_file(folder, top)`; each distinct
/// settings file a ruff rule uses (its `config` joined to `folder`, else `found`) is read once by `project_settings_of`;
/// under settings_win tao, each one a rule other than `ruff-project` runs with whose settings read and hold a silencer
/// gets its `StrippedCopy` (or the message of why it could not be written), which lives as long as the value.
pub(crate) fn ruff_merge_of(file: &RuleFile, folder: Option<&Path>, top: &Path) -> RuffMerge {
    let read = |path: &Path| std::fs::read_to_string(path).ok();
    let found = folder.and_then(|folder| ruff_settings_file(folder, top));
    // Each settings file in first use, and whether a rule other than `ruff-project` runs with it.
    let mut used: Vec<(PathBuf, bool)> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let config = folder.zip(rule.config.as_deref()).map(|(folder, config)| folder.join(config));
        let Some(path) = config.or_else(|| found.clone()) else { continue };
        let tao = rule.id != RUFF_PROJECT;
        match used.iter_mut().find(|(seen, _)| *seen == path) {
            Some((_, by_tao)) => *by_tao |= tao,
            None => used.push((path, tao)),
        }
    }
    let settings: Vec<_> = used.iter().map(|(path, _)| (path.clone(), project_settings_of(path, &read))).collect();
    let copied = used.iter().zip(&settings).filter(|((_, by_tao), _)| file.settings_win == SettingsWin::Tao && *by_tao);
    let stripped = copied
        .filter_map(|((path, _), (_, settings))| {
            let settings = settings.as_ref().ok().filter(|settings| !settings.silencers.is_empty())?;
            Some((path.clone(), StrippedCopy::write(settings, &read).map_err(|error| error.to_string())))
        })
        .collect();
    let tao_checks = file.rules.iter().filter(|rule| rule.engine == Engine::Ruff && rule.id != RUFF_PROJECT);
    RuffMerge {
        settings_win: file.settings_win,
        tao: tao_silencers(&file.rules),
        tao_checks: tao_checks.map(|rule| rule.check.clone()).collect(),
        found,
        settings,
        stripped,
    }
}
