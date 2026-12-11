//! `merged_cmd`: the check run of one ruff rule under the merge with the project's ruff settings.

use super::{ruff_targets, silencer_args, RuffMerge, Silencer, RUFF, RUFF_PROJECT};
use crate::program_for::program_for;
use procio::Cmd;
use rules::{RelPath, Rule, SettingsWin};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The check run of ruff rule `rule` in `folder` (the rule file's canonical folder), narrowed to `only`, with the
/// threshold arguments `threshold` (without the rule's config, which this passes itself). It reads `merge` only,
/// never the disk. S, the rule's settings file, is its `config` joined to `folder` when set, else `merge.found`:
/// - no S: in `folder`, `--isolated --select=<check>`, so no ruff settings above the repository's top and no
///   user settings apply (proof i1-i4; `--isolated` refuses a settings file, i5, so it is never given one);
/// - S whose settings did not read: in `folder`, `--select=<check> --config=<the config as the rule wrote it, or S>`,
///   so ruff reports its own error;
/// - the project's side (settings_win project, or the `ruff-project` rule): in S's folder, `--config=<S>`, the
///   pick, and the silencer argument holding the project's ignore-type silencers, then Tao's: any Tao selection
///   re-enables a code the project's `ignore` turns off, so they are re-asserted as one `"*"` per-file entry; the
///   project's per-file entries stay in its file and hold under any selection (proof m1, L1-L11);
/// - Tao's side (settings_win tao, a Tao rule): as the project's side, with `--config=` the stripped copy of S when S's
///   settings hold a silencer (S itself when none), and Tao's silencers only. A copy that could not be made is `Err`
///   `cannot make the stripped copy of the ruff settings <S>: <why>`, the why from `merge.stripped` (`it was not made`
///   when it has no entry for S): running on S itself would let the project's silencers win.
///
/// Relative paths in a `--config` file resolve from the folder ruff runs in, hence S's folder (proof r1-r4), and with
/// `--config` ruff reads that one file only (d1, d2). The pick is `--extend-select=` only when S is `merge.found` (the
/// rule has no config) and its settings select codes, so the project's selection still runs; a rule's own config file
/// is not the project's and its selectors add nothing, so it gets `--select=`. Targets: `ruff_targets`.
pub(crate) fn merged_cmd(
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    threshold: &[OsString],
) -> Result<Cmd, String> {
    let config = rule.config.as_deref().map(|config| folder.join(config));
    let own = config.is_some();
    let select = joined("--select=", &rule.check);
    let Some(path) = config.or_else(|| merge.found.clone()) else {
        return Ok(built(folder, folder, only, vec!["--isolated".into(), select], threshold, &merge.tao));
    };
    let Some(settings) = merge.settings.iter().find(|(file, _)| *file == path).and_then(|(_, read)| read.as_ref().ok())
    else {
        let written = rule.config.as_deref().map_or_else(|| path.clone(), PathBuf::from);
        return Ok(built(folder, folder, only, vec![select, joined("--config=", &written)], threshold, &merge.tao));
    };
    let (given, silencers) = if merge.settings_win == SettingsWin::Project || rule.id == RUFF_PROJECT {
        let project = settings.silencers.iter().filter(|silencer| silencer.glob.is_none());
        (path.clone(), project.chain(&merge.tao).cloned().collect())
    } else if settings.silencers.is_empty() {
        (path.clone(), merge.tao.clone())
    } else {
        let why = |what: &str| format!("cannot make the stripped copy of the ruff settings {}: {what}", path.display());
        match merge.stripped.iter().find(|(file, _)| *file == path).map(|(_, made)| made) {
            Some(Ok(copy)) => (copy.path.clone(), merge.tao.clone()),
            Some(Err(err)) => return Err(why(err)),
            None => return Err(why("it was not made")),
        }
    };
    let pick = if !own && !settings.selectors.is_empty() { "--extend-select=" } else { "--select=" };
    let lead = vec![joined("--config=", &given), joined(pick, &rule.check)];
    Ok(built(folder, path.parent().unwrap_or(folder), only, lead, threshold, &silencers))
}

/// RUFF's check run in `folder` with `lead`, `threshold` and `silencers`' argument, its targets placed for `cwd`.
fn built(folder: &Path, cwd: &Path, only: &[RelPath], lead: Vec<OsString>, threshold: &[OsString], silencers: &[Silencer]) -> Cmd {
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
