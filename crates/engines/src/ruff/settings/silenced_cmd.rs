use crate::command_line_units::command_line_units;
use crate::path_batches::path_batches;
use crate::ruff::{ruff_targets, RUFF};
use crate::with_paths::with_paths;
use ports::Cmd;
use program_path::strip_verbatim_disk;
use rules::RelPath;
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn silenced_cmd(
    checks: &[&str],
    folder: &Path,
    only: &[RelPath],
    config: Option<&Path>,
    cwd: &Path,
    extra: &[OsString],
    files: &dyn ports::Files,
) -> impl Iterator<Item = Cmd> {
    let mut args: Vec<OsString> = RUFF.args.iter().map(OsString::from).collect();
    args.push(match config {
        Some(config) => {
            let mut arg = OsString::from("--config=");
            arg.push(strip_verbatim_disk(config));
            arg
        }
        None => OsString::from("--isolated"),
    });
    args.push(OsString::from(format!("--select={}", checks.join(","))));
    args.extend_from_slice(extra);
    args.extend(RUFF.after.iter().map(OsString::from));
    let cmd = Cmd { args, cwd: Some(folder.to_path_buf()), ..Cmd::new(RUFF.program) };
    let (cmd, paths) = ruff_targets(cmd, folder, only, cwd, files);
    path_batches(command_line_units(&cmd.program, &cmd.args), &paths)
        .into_iter()
        .map(move |range| with_paths(&cmd, &paths[range]))
}
