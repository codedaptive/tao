//! `run_markdownlint_with`: markdownlint-cli2's flow for one rule, with the listing and the filesystem given.

use super::{cctao_options, config_stop};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, Entry, TempDir};
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use rules::{RelPath, Rule};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn run_markdownlint_with(
    list: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    is_file: &dyn Fn(&Path) -> bool,
    read: &dyn Fn(&Path) -> io::Result<String>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let listed = list(folder)?;
    if let Some(stop) = no_script(rule, &listed) {
        return Err(stop);
    }
    let mut files = under_only(
        listed.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect(),
        host.only,
    )?;
    files.sort();
    if let Some(stop) = config_stop(&rule.check, folder, &files, is_file, read) {
        return Err(stop);
    }
    let (name, text) = cctao_options();
    let temp = TempDir::write("markdownlint", name, text).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write cctao's markdownlint-cli2 options module: {err}"),
    })?;
    let mut cmd = entry_cmd(entry, OsStr::new(&rule.check), &[], None, folder);
    cmd.args.extend([OsString::from("--config"), temp.path.join(name).into_os_string()]);
    cmd.args.extend(files.iter().map(|file| {
        let mut arg = OsString::from(":");
        arg.push(file);
        arg
    }));
    let ran = check_run(&cmd, host);
    drop(temp);
    let out = ran?;
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
