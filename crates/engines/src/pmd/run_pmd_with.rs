use crate::entry::{run_plain_with, Entry, Plain, TempFile};
use crate::host::Host;
use crate::no_script::no_script;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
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
    let kept: Vec<_> = listed
        .iter()
        .filter(|file| rule.applies(&RelPath::from_path(file)))
        .map(|file| file.to_string_lossy())
        .collect();
    if let Some(file) = kept.iter().find(|file| file.contains(',')) {
        let stderr = format!("{file}: pmd reads ',' in --file-list as a separator, so cctao cannot hand it this file");
        return Err(Stop::Failed { code: None, stderr });
    }
    let lines: String = kept.iter().map(|file| format!("{file}\n")).collect();
    let list = TempFile::write(host.ports.files, "pmd-files", "txt", &lines)
        .map_err(|err| Stop::Failed { code: None, stderr: format!("cannot write PMD's file list: {err}") })?;
    let mut arg = OsString::from("--file-list=");
    arg.push(&list.path);
    let plain = Plain {
        paths: None,
        place: &|_, cmd, _| {
            let mut cmd = cmd.clone();
            cmd.args.push(arg.clone());
            cmd.env_remove.push(OsString::from("CLASSPATH"));
            cmd
        },
    };
    run_plain_with(entry, rule, folder, host, &plain)
}
