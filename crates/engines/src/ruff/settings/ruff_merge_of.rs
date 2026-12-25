use super::{project_settings_of, ruff_settings_file_in, rule_settings_file, tao_silencers, RuffMerge, StrippedCopy};
use crate::held_text::held_text;
use crate::ruff::RUFF_PROJECT;
use crate::unreadable_why::unreadable_why;
use ports::{FileError, Files};
use program_path::folded;
use rules::{Engine, RuleFile, SettingsWin};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

type Held = Result<Option<String>, FileError>;

pub(crate) fn ruff_merge_of<'a>(
    file: &RuleFile,
    folder: Option<&Path>,
    top: &Path,
    files: &'a dyn Files,
) -> RuffMerge<'a> {
    let held = RefCell::new(Vec::new());
    let found = folder.and_then(|folder| {
        ruff_settings_file_in(folder, top, &|path| read_once(path, &held, files)?.ok_or(FileError::NotFound))
    });
    let mut used: Vec<(PathBuf, bool)> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let Some(path) = folder.and_then(|folder| rule_settings_file(rule, folder, found.as_deref())) else { continue };
        let tao = rule.id != RUFF_PROJECT;
        match used.iter_mut().find(|(seen, _)| *seen == path) {
            Some((_, by_tao)) => *by_tao |= tao,
            None => used.push((path, tao)),
        }
    }
    let mut unreadable = Vec::new();
    let settings: Vec<_> = used.iter()
        .map(|(path, _)| {
            let why = RefCell::new(None);
            let read = project_settings_of(path, &|file| {
                let text = read_once(file, &held, files);
                if let Err(err) = &text {
                    why.borrow_mut().get_or_insert_with(|| unreadable_why(file, err));
                }
                text?.ok_or(FileError::NotFound)
            });
            unreadable.extend(why.into_inner().map(|why| (path.clone(), why)));
            (path.clone(), read)
        })
        .collect();
    let texts: Vec<(PathBuf, String)> =
        held.into_inner().into_iter().filter_map(|(file, text)| Some((file, text.ok()??))).collect();
    let copied = used.iter().zip(&settings).filter(|((_, by_tao), _)| file.settings_win == SettingsWin::Tao && *by_tao);
    let stripped = copied
        .filter_map(|((path, _), (_, settings))| {
            let settings = settings.as_ref().ok().filter(|settings| !settings.silencers.is_empty())?;
            Some((path.clone(), StrippedCopy::write(settings, &texts, files)))
        })
        .collect();
    let tao_checks = file.rules.iter().filter(|rule| rule.engine == Engine::Ruff && rule.id != RUFF_PROJECT);
    RuffMerge {
        settings_win: file.settings_win,
        tao: tao_silencers(&file.rules),
        tao_checks: tao_checks.map(|rule| rule.check.clone()).collect(),
        found,
        settings,
        texts,
        unreadable,
        stripped,
    }
}

fn read_once(file: &Path, held: &RefCell<Vec<(PathBuf, Held)>>, files: &dyn Files) -> Held {
    let key = folded(file);
    if let Some((_, text)) = held.borrow().iter().find(|(seen, _)| *seen == key) {
        return text.clone();
    }
    let text = held_text(file, files);
    held.borrow_mut().push((key, text.clone()));
    text
}
