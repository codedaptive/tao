use super::{config_suppression, mypy_cmd, mypy_config, python_files};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::failed::failed;
use crate::fits_or_stop::fits_or_stop;
use crate::held_or_why::held_or_why;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::types::{Hit, Stop};
use ports::Files;
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn run_mypy(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = python_files(folder, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept: Vec<PathBuf> =
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect();
    let config = match &rule.config {
        Some(config) => Some(crate::joined_unless_rooted::joined_unless_rooted(folder, config)),
        None => mypy_config(
            folder,
            &repo_top(folder, host.ports).unwrap_or_else(|_| folder.to_path_buf()),
            &|path| held_or_why(path, host.ports.files),
        )
        .map_err(failed)?,
    };
    if let Some(config) = &config {
        silenced(config, folder, &rule.check, host.ports.files)?;
    }
    let cmd = mypy_cmd(entry, &rule.check, config.as_deref(), &kept, folder, host.ports);
    fits_or_stop(&cmd)?;
    let out = check_run(&cmd, host, rule)?;
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}

fn silenced(config: &Path, folder: &Path, check: &str, files: &dyn Files) -> Result<(), Stop> {
    let name = config.strip_prefix(folder).unwrap_or(config).display().to_string();
    let text =
        files.read_text(config).map_err(|err| failed(format!("mypy config {name} cannot be read: {err}")))?;
    match config_suppression(&name, &text, check) {
        Ok(None) => Ok(()),
        Ok(Some(why)) | Err(why) => Err(failed(why)),
    }
}
