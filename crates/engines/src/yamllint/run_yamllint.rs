use super::{config_data, is_yaml_source, yamllint_config};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use ports::FileKind;
use rules::{RelPath, Rule};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn run_yamllint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_yaml_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let files = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    let top = repo_top(folder, host.ports)?;
    let is_file = |path: &Path| host.ports.files.read_info(path).is_ok_and(|info| info.kind == FileKind::File);
    let base = yamllint_config(rule.config.as_deref(), folder, &top, &is_file);
    if let Some(path) = base.as_deref().filter(|path| rule.config.is_some() && !is_file(path)) {
        return Err(failed(format!("the rule's yamllint config {} is not a file", path.display())));
    }
    let data = config_data(base.as_deref(), &rule.check).map_err(failed)?;
    let mut cmd = entry_cmd(entry, OsStr::new(&rule.check), &[], None, folder, host.ports);
    cmd.args.extend([OsString::from("-d"), OsString::from(data), OsString::from("--")]);
    cmd.args.extend(files.into_iter().map(PathBuf::into_os_string));
    let out = check_run(&cmd, host, rule)?;
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
