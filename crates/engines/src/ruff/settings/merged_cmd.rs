//! `merged_cmd`: the check run of one ruff rule under the merge with the project's ruff settings.

use super::{rebased_silencer, rule_settings_file, silencer_args, RuffMerge, Silencer};
use crate::ruff::{ruff_targets, RUFF, RUFF_PROJECT};
use crate::program_for::program_for;
use procio::Cmd;
use rules::{RelPath, Rule, SettingsWin};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The check run of ruff rule `rule` in `folder` (the rule file's canonical folder), narrowed to `only`, with the
/// threshold arguments `threshold` (without the rule's config, which this passes itself). It reads `merge` only,
/// never the disk. S, the rule's settings file, is `rule_settings_file` of `folder` and `merge.found`:
/// - no S: in `folder`, `--isolated --select=<check>`, so no ruff settings above the repository's top and no
///   user settings apply (proof i1-i4; `--isolated` refuses a settings file, i5, so it is never given one);
/// - S whose settings did not read (`unread`): under settings_win tao, a Tao rule is `Err`
///   `cannot make the stripped copy of the ruff settings <S>: ` followed by the read error, or `it was not read`, since
///   no copy can be made from it;
///   otherwise, and for `ruff-project`, which runs on S itself and so has no copy to fail, in `folder`,
///   `--select=<check> --config=<the config as the rule wrote it, or S>`, so ruff reports its own error;
/// - the project's side (settings_win project, or the `ruff-project` rule): in S's folder, `--config=<S>`, the
///   pick, and the silencer argument holding the project's ignore-type silencers, then Tao's: any Tao selection
///   re-enables a code the project's `ignore` turns off, so they are re-asserted as one `"*"` per-file entry; the
///   project's per-file entries stay in its file and hold under any selection (proof m1, L1-L11);
/// - Tao's side (settings_win tao, a Tao rule): as the project's side, with `--config=` the stripped copy of S when S's
///   settings hold a silencer (S itself when none), and Tao's silencers only. A copy that could not be made is `Err`
///   `cannot make the stripped copy of the ruff settings <S>: <why>`, the why from `merge.stripped` (`it was not read`
///   when it has no entry for S): running on S itself would let the project's silencers win.
///
/// Relative paths in a `--config` file resolve from the folder ruff runs in, hence S's folder (proof r1-r4), and with
/// `--config` ruff reads that file and the files its `extend` names, never a deeper one (SPEC-engine-settings section 1
/// How, The settings file passed). A per-file glob given on the command line resolves from that folder too, so each run
/// in S's folder passes Tao's silencers through `rebased_silencer` (they are written from `folder`); the runs in
/// `folder` pass them as written. The pick is `--extend-select=` only when S is `merge.found` (the rule has no config)
/// and its settings select codes, so the project's selection still runs; a rule's own config file is not the project's
/// and its selectors add nothing, so it gets `--select=`. Targets: `ruff_targets`.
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
            None => return Err(copy_failed(&path, "it was not read")),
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
