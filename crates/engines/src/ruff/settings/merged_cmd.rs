use super::{rebased_silencer, rule_settings_file, silencer_args, RuffMerge, Silencer};
use crate::ruff::{ruff_targets, RUFF, RUFF_PROJECT};
use crate::program_for::program_for;
use procio::Cmd;
use rules::{RelPath, Rule, SettingsWin};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn merged_cmd(
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    threshold: &[OsString],
) -> Result<Cmd, String> {
    let own = rule.config.is_some();
    let Some(path) = rule_settings_file(rule, folder, merge.found.as_deref()) else {
        let lead = vec!["--isolated".into(), joined("--select=", &rule.check)];
        return Ok(built(folder, folder, only, lead, threshold, &merge.tao));
    };
    let read = merge.settings.iter().find(|(file, _)| *file == path).map(|(_, read)| read);
    let Some(Ok(settings)) = read else {
        return unread(rule, folder, only, merge, threshold, &path, read.and_then(|read| read.as_ref().err()));
    };
    let cwd = path.parent().unwrap_or(folder);
    let tao: Vec<Silencer> = merge.tao.iter().map(|silencer| rebased_silencer(silencer, folder, cwd)).collect();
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
    Ok(built(folder, cwd, only, lead, threshold, &silencers))
}

/// The run of `rule` whose settings file `path` did not read (`err`, the read error; None when the merge holds no
/// entry for it). Under settings_win tao a Tao rule runs on the stripped copy of `path`, which cannot be made from
/// settings that did not read, so it is `Err` `copy_failed` with that error (`it was not read` when None): running on
/// `path` unstripped would let the project's silencers win. `ruff-project` runs on the settings file itself, not a
/// copy, so it has no copy to fail and runs as below. Otherwise it runs in `folder` with `--config=` the config as the
/// rule wrote it (else `path`), so ruff reports its own error.
fn unread(
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    threshold: &[OsString],
    path: &Path,
    err: Option<&String>,
) -> Result<Cmd, String> {
    if merge.settings_win == SettingsWin::Tao && rule.id != RUFF_PROJECT {
        return Err(copy_failed(path, err.map_or("it was not read", String::as_str)));
    }
    let written = rule.config.as_deref().map_or_else(|| path.to_path_buf(), PathBuf::from);
    let lead = vec![joined("--select=", &rule.check), joined("--config=", &written)];
    Ok(built(folder, folder, only, lead, threshold, &merge.tao))
}

/// The error of a run whose stripped copy of `path` cannot be made, `why` the reason.
fn copy_failed(path: &Path, why: &str) -> String {
    format!("cannot make the stripped copy of the ruff settings {}: {why}", path.display())
}

/// RUFF's check run in `folder` with `lead`, `threshold` and `silencers`' argument, its targets placed for `cwd`.
fn built(
    folder: &Path,
    cwd: &Path,
    only: &[RelPath],
    lead: Vec<OsString>,
    threshold: &[OsString],
    silencers: &[Silencer],
) -> Cmd {
    let mut args: Vec<OsString> = RUFF.args.iter().map(OsString::from).collect();
    args.extend(lead);
    args.extend_from_slice(threshold);
    args.extend(silencer_args(silencers));
    args.extend(RUFF.after.iter().map(OsString::from));
    let cmd = Cmd { args, cwd: Some(folder.to_path_buf()), ..Cmd::new(program_for(&RUFF, Some(folder))) };
    ruff_targets(cmd, folder, only, cwd)
}

/// `flag` and `value` as one argument.
fn joined(flag: &str, value: impl AsRef<OsStr>) -> OsString {
    let mut arg = OsString::from(flag);
    arg.push(value);
    arg
}
