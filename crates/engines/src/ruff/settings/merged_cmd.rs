use super::{rebased_tao, rule_settings_file, silencer_args, ProjectSettings, RuffMerge, Silencer};
use crate::ruff::{ruff_targets, RUFF, RUFF_PROJECT};
use ports::Cmd;
use program_path::strip_verbatim_disk;
use rules::{RelPath, Rule, SettingsWin};
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn merged_cmd(
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    threshold: &[OsString],
    files: &dyn ports::Files,
) -> Result<(Cmd, Vec<OsString>), String> {
    let own = rule.config.is_some();
    let Some(path) = rule_settings_file(rule, folder, merge.found.as_deref()) else {
        let lead = vec!["--isolated".into(), joined("--select=", &rule.check)];
        return Ok(built(folder, folder, only, lead, threshold, &merge.tao, files));
    };
    let keep_project = merge.settings_win == SettingsWin::Project || rule.id == RUFF_PROJECT;
    let read = settings_for_run(merge, &path, keep_project)?;
    let cwd = path.parent().unwrap_or(folder);
    let tao = rebased_tao(&merge.tao, folder, cwd)?;
    let Some(settings) = read else {
        let lead = vec![joined("--select=", &rule.check), joined("--config=", strip_verbatim_disk(&path))];
        return Ok(built(folder, cwd, only, lead, threshold, &tao, files));
    };
    let (given, silencers) = if keep_project {
        let project = settings.silencers.iter().filter(|silencer| silencer.glob.is_none()).cloned();
        (path.clone(), project.chain(tao).collect())
    } else if settings.silencers.is_empty() {
        (path.clone(), tao)
    } else {
        match merge.stripped.iter().find(|(file, _)| *file == path).map(|(_, made)| made) {
            Some(Ok(copy)) => (copy.path.clone(), tao),
            Some(Err(err)) => return Err(copy_failed(&settings.path, err)),
            None => return Err(copy_failed(&settings.path, "it was not made")),
        }
    };
    let pick = if !own && !settings.selectors.is_empty() { "--extend-select=" } else { "--select=" };
    let lead = vec![joined("--config=", strip_verbatim_disk(&given)), joined(pick, &rule.check)];
    Ok(built(folder, cwd, only, lead, threshold, &silencers, files))
}

fn settings_for_run<'a>(
    merge: &'a RuffMerge,
    path: &Path,
    keep_project: bool,
) -> Result<Option<&'a ProjectSettings>, String> {
    match merge.settings.iter().find(|(file, _)| file == path) {
        Some((_, Ok(settings))) => Ok(Some(settings)),
        _ if keep_project => Ok(None),
        Some((_, Err(err))) => Err(merge.unreadable.iter().find(|(file, _)| file == path)
            .map_or_else(|| copy_failed(path, err), |(_, why)| why.clone())),
        None => Err(copy_failed(path, "it was not read")),
    }
}

fn copy_failed(path: &Path, why: &str) -> String {
    format!("cannot make the stripped copy of the ruff settings {}: {why}", path.display())
}

fn built(
    folder: &Path,
    cwd: &Path,
    only: &[RelPath],
    lead: Vec<OsString>,
    threshold: &[OsString],
    silencers: &[Silencer],
    files: &dyn ports::Files,
) -> (Cmd, Vec<OsString>) {
    let mut args: Vec<OsString> = RUFF.args.iter().map(OsString::from).collect();
    args.extend(lead);
    args.extend_from_slice(threshold);
    args.extend(silencer_args(silencers));
    args.extend(RUFF.after.iter().map(OsString::from));
    let cmd = Cmd { args, cwd: Some(folder.to_path_buf()), ..Cmd::new(RUFF.program) };
    ruff_targets(cmd, folder, only, cwd, files)
}

fn joined(flag: &str, value: impl AsRef<OsStr>) -> OsString {
    let mut arg = OsString::from(flag);
    arg.push(value);
    arg
}
