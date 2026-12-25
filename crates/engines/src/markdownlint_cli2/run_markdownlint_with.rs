use super::{applying_configs, cctao_options, config_stop, options_file_why};
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, Entry, TempDir};
use crate::file_or_noted::file_or_noted;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::refuse_unread::refuse_unread;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::with_paths::with_paths;
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn run_markdownlint_with(
    list: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    is_file: &dyn Fn(&Path) -> Result<bool, ports::FileError>,
    read: &dyn Fn(&Path) -> Result<String, ports::FileError>,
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
        listed.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    files.sort();
    let unread = RefCell::new(None);
    let is_file = |path: &Path| file_or_noted(is_file(path), path, &unread);
    options_file_why(folder, &files, &is_file);
    applying_configs(folder, &files, &is_file);
    refuse_unread(&unread)?;
    let stop = config_stop(&rule.check, folder, &files, &is_file, read);
    refuse_unread(&unread)?;
    if let Some(stop) = stop {
        return Err(stop);
    }
    let (name, text) = cctao_options();
    let temp = TempDir::write(host.ports.files, "markdownlint", name, text).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write cctao's markdownlint-cli2 options module: {err}"),
    })?;
    let cmd = entry_cmd(entry, temp.path.join(name).as_os_str(), &[], None, folder, host.ports);
    let paths: Vec<_> = files.iter().map(|file| {
        let mut arg = OsString::from(":");
        arg.push(file);
        arg
    }).collect();
    let read = |_: &[OsString], out: &ports::Output| {
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    };
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &read)?;
    drop(temp);
    Ok(batches.into_iter().flatten().collect())
}
