//! `silenced_cmd`: the ruff run that shows what the settings' silencers took out, and the glob run that places it.

use crate::ruff::{ruff_targets, RUFF};
use crate::program_for::program_for;
use procio::Cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::Path;

/// `ruff check --no-cache --output-format json`, then `--config=<config>` (the stripped copy of the settings, or the
/// settings themselves when they hold no silencer), or `--isolated` with no settings file, then
/// `--select=<checks comma-joined>`, then `extra`, then the targets as `ruff_targets` places them: narrowed to `only`,
/// absolute when `cwd` (the settings file's folder) is not `folder` (the rule file's canonical folder). This run
/// carries no silencer, so it gives every finding the checks select; the findings a rule's own run lacks are
/// the ones the silencers took out (proof m3). `extra` is the glob run's override (proof m4), placed after
/// the selection and before the targets. Pure: it reads nothing.
pub(crate) fn silenced_cmd(checks: &[&str], folder: &Path, only: &[RelPath], config: Option<&Path>, cwd: &Path, extra: &[OsString]) -> Cmd {
    let mut args: Vec<OsString> = RUFF.args.iter().map(OsString::from).collect();
    args.push(match config {
        Some(config) => {
            let mut arg = OsString::from("--config=");
            arg.push(config);
            arg
        }
        None => OsString::from("--isolated"),
    });
    args.push(OsString::from(format!("--select={}", checks.join(","))));
    args.extend_from_slice(extra);
    args.extend(RUFF.after.iter().map(OsString::from));
    let cmd = Cmd { args, cwd: Some(folder.to_path_buf()), ..Cmd::new(program_for(&RUFF, Some(folder))) };
    ruff_targets(cmd, folder, only, cwd)
}
