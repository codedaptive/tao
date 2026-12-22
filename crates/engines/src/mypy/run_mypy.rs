use super::{config_suppression, mypy_cmd, mypy_config, python_files};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn run_mypy(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = python_files(folder, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept: Vec<PathBuf> =
        files.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect();
    let config = match &rule.config {
        Some(config) => Some(folder.join(config)),
        None => mypy_config(
            folder,
            &repo_top(folder, host.ports).unwrap_or_else(|_| folder.to_path_buf()),
            &|path| std::fs::read_to_string(path).ok(),
        ),
    };
    if let Some(config) = &config {
        silenced(config, folder, &rule.check)?;
    }
    let out = check_run(&mypy_cmd(entry, &rule.check, config.as_deref(), &kept, folder, host.ports), host, rule)?;
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}

fn silenced(config: &Path, folder: &Path, check: &str) -> Result<(), Stop> {
    let name = config.strip_prefix(folder).unwrap_or(config).display().to_string();
    let text =
        std::fs::read_to_string(config).map_err(|err| failed(format!("mypy config {name} cannot be read: {err}")))?;
    match config_suppression(&name, &text, check) {
        Ok(None) => Ok(()),
        Ok(Some(why)) | Err(why) => Err(failed(why)),
    }
}
