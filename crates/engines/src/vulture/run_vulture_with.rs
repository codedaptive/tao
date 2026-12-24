use super::exclude_arg;
use crate::entry::{run_plain_with, Entry, Plain};
use crate::host::Host;
use crate::too_long::too_long;
use crate::types::{Hit, Stop};
use crate::with_paths::with_paths;
use ports::Cmd;
use rules::Rule;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn run_vulture_with(
    ignored: &dyn Fn(&Path) -> Result<Vec<(PathBuf, bool)>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let exclude = exclude_arg(&ignored(folder)?).map_err(|stderr| Stop::Failed { code: None, stderr })?;
    let plain = Plain {
        paths: None,
        place: &|_, cmd, batch| {
            let mut cmd = cmd.clone();
            if let Some(exclude) = &exclude {
                cmd.args.insert(cmd.args.len().saturating_sub(1), exclude.clone());
            }
            with_paths(&cmd, batch)
        },
    };
    let run = |cmd: &Cmd| {
        if let Some(err) = too_long(cmd) {
            return Err(err);
        }
        let mut cmd = cmd.clone();
        cmd.env.push((OsString::from("PYTHONWARNINGS"), OsString::from("ignore")));
        (host.run)(&cmd)
    };
    run_plain_with(entry, rule, folder, &Host { run: &run, ..*host }, &plain)
}
