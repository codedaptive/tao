//! `run_vulture_with`: vulture's flow for one rule, leaving out what a given probe says git ignores, with Python's
//! warnings silenced.

use super::exclude_arg;
use crate::entry::{run_plain, Entry};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::Cmd;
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
    let run = |cmd: &Cmd| {
        let mut cmd = cmd.clone();
        cmd.env.push((OsString::from("PYTHONWARNINGS"), OsString::from("ignore")));
        if let Some(exclude) = &exclude {
            cmd.args.insert(cmd.args.len().saturating_sub(1), exclude.clone());
        }
        (host.run)(&cmd)
    };
    run_plain(entry, rule, folder, &Host { run: &run, ..*host })
}
