use super::{project_settings_of, ruff_settings_file, rule_settings_file, tao_silencers, RuffMerge, StrippedCopy};
use crate::ruff::RUFF_PROJECT;
use rules::{Engine, RuleFile, SettingsWin};
use std::path::{Path, PathBuf};

pub(crate) fn ruff_merge_of(file: &RuleFile, folder: Option<&Path>, top: &Path) -> RuffMerge {
    let found = folder.and_then(|folder| ruff_settings_file(folder, top));
    let mut used: Vec<(PathBuf, bool)> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let Some(path) = folder.and_then(|folder| rule_settings_file(rule, folder, found.as_deref())) else { continue };
        let tao = rule.id != RUFF_PROJECT;
        match used.iter_mut().find(|(seen, _)| *seen == path) {
            Some((_, by_tao)) => *by_tao |= tao,
            None => used.push((path, tao)),
        }
    }
    let settings: Vec<_> = used.iter()
        .map(|(path, _)| (path.clone(), project_settings_of(path, &|p| std::fs::read_to_string(p))))
        .collect();
    let copied = used.iter().zip(&settings).filter(|((_, by_tao), _)| file.settings_win == SettingsWin::Tao && *by_tao);
    let stripped = copied
        .filter_map(|((path, _), (_, settings))| {
            let settings = settings.as_ref().ok().filter(|settings| !settings.silencers.is_empty())?;
            let copy = StrippedCopy::write(settings, &|p| std::fs::read_to_string(p).ok());
            Some((path.clone(), copy.map_err(|error| error.to_string())))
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
