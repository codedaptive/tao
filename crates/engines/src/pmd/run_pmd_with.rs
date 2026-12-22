//! `run_pmd_with`: PMD's flow for one rule, the Java files it checks listed through a given lister and handed over in
//! a file list.

use crate::entry::{run_plain, Entry, TempFile};
use crate::host::Host;
use crate::no_script::no_script;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use procio::Cmd;
use rules::{RelPath, Rule};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn run_pmd_with(
    files: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let listed = under_only(files(folder)?, host.only)?;
    if let Some(stop) = no_script(rule, &listed) {
        return Err(stop);
    }
    let kept: Vec<_> = listed.iter().map(|file| file.to_string_lossy()).filter(|file| rule.applies(&RelPath::new(file))).collect();
    if let Some(file) = kept.iter().find(|file| file.contains(',')) {
        let stderr = format!("{file}: pmd reads ',' in --file-list as a separator, so cctao cannot hand it this file");
        return Err(Stop::Failed { code: None, stderr });
    }
    let lines: String = kept.iter().map(|file| format!("{file}\n")).collect();
    let list = TempFile::write(host.ports.files, "pmd-files", "txt", &lines)
        .map_err(|err| Stop::Failed { code: None, stderr: format!("cannot write PMD's file list: {err}") })?;
    let run = |cmd: &Cmd| {
        let mut cmd = cmd.clone();
        let mut arg = OsString::from("--file-list=");
        arg.push(&list.path);
        cmd.args.push(arg);
        cmd.env_remove.push(OsString::from("CLASSPATH"));
        (host.run)(&cmd)
    };
    run_plain(entry, rule, folder, &Host { run: &run, ..*host })
}
