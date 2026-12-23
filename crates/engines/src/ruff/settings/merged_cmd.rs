use super::{rebased_silencer, rule_settings_file, silencer_args, RuffMerge, Silencer};
use crate::ruff::{ruff_targets, RUFF, RUFF_PROJECT};
use ports::Cmd;
use rules::{RelPath, Rule, SettingsWin};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn merged_cmd(
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    threshold: &[OsString],
    files: &dyn ports::Files,
) -> Result<Cmd, String> {
    let own = rule.config.is_some();
    let Some(path) = rule_settings_file(rule, folder, merge.found.as_deref()) else {
        let lead = vec!["--isolated".into(), joined("--select=", &rule.check)];
        return Ok(built(folder, folder, only, lead, threshold, &merge.tao, files));
    };
    let read = merge.settings.iter().find(|(file, _)| *file == path).map(|(_, read)| read);
    let Some(Ok(settings)) = read else {
        let lead = unread(rule, merge, &path, read.and_then(|read| read.as_ref().err()))?;
        return Ok(built(folder, folder, only, lead, threshold, &merge.tao, files));
    };
    let cwd = path.parent().unwrap_or(folder);
    let tao = merge.tao.iter()
        .map(|silencer| rebased_silencer(silencer, folder, cwd))
        .collect::<Result<Vec<Silencer>, String>>()?;
    let (given, silencers) = if merge.settings_win == SettingsWin::Project || rule.id == RUFF_PROJECT {
        let project = settings.silencers.iter().filter(|silencer| silencer.glob.is_none()).cloned();
        (path.clone(), project.chain(tao).collect())
    } else if settings.silencers.is_empty() {
        (path.clone(), tao)
    } else {
        match merge.stripped.iter().find(|(file, _)| *file == path).map(|(_, made)| made) {
            Some(Ok(copy)) => (copy.path.clone(), tao),
            Some(Err(err)) => return Err(copy_failed(&path, err)),
            None => return Err(copy_failed(&path, "it was not made")),
        }
    };
    let pick = if !own && !settings.selectors.is_empty() { "--extend-select=" } else { "--select=" };
    let lead = vec![joined("--config=", &given), joined(pick, &rule.check)];
    Ok(built(folder, cwd, only, lead, threshold, &silencers, files))
}

fn unread(
    rule: &Rule,
    merge: &RuffMerge,
    path: &Path,
    err: Option<&String>,
) -> Result<Vec<OsString>, String> {
    if merge.settings_win == SettingsWin::Tao && rule.id != RUFF_PROJECT {
        return Err(copy_failed(path, err.map_or("it was not read", String::as_str)));
    }
    let written = rule.config.as_deref().map_or_else(|| path.to_path_buf(), PathBuf::from);
    Ok(vec![joined("--select=", &rule.check), joined("--config=", &written)])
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
) -> Cmd {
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
