use super::{hadolint_cmd, hadolint_config, hadolint_vars, ignored_listed, is_dockerfile, not_listed};
use crate::is_file_at::is_file_at;
use crate::check_batched::check_batched;
use crate::entry::{Entry, TempFile};
use crate::failed::failed;
use crate::file_or_noted::file_or_noted;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::with_paths::with_paths;
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn run_hadolint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_dockerfile, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    not_listed(include_str!("hadolint_codes.txt"), &rule.check)?;
    let unread = RefCell::new(None);
    let is_file = |path: &Path| file_or_noted(is_file_at(host.ports.files, path), path, &unread);
    let found = hadolint_config(folder, rule.config.as_deref(), &is_file);
    if let Some(why) = unread.take() {
        return Err(failed(why));
    }
    let (config, _empty) = match found {
        Some(config) => {
            unignored(&config, folder, host.ports.files)?;
            (config, None)
        }
        None => {
            let temp = TempFile::write(host.ports.files, "hadolint-config", "yaml", "{}\n").map_err(|err| failed(format!("cannot write the empty hadolint config: {err}")))?;
            (temp.path.clone(), Some(temp))
        }
    };
    let removed = hadolint_vars(host.ports.vars.iter().map(|(name, _)| name.to_os_string()));
    let cmd = hadolint_cmd(entry, &rule.check, &config, folder, &removed, host.ports);
    let paths: Vec<_> = kept.into_iter().map(PathBuf::into_os_string).collect();
    let read = |_: &[OsString], out: &ports::Output| {
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    };
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &read)?;
    Ok(batches.into_iter().flatten().collect())
}

fn unignored(config: &Path, folder: &Path, files: &dyn ports::Files) -> Result<(), Stop> {
    let name = config.strip_prefix(folder).unwrap_or(config).display().to_string();
    let text =
        files.read_text(config).map_err(|err| failed(format!("hadolint config {name} cannot be read: {err}")))?;
    ignored_listed(&name, &text).map_or(Ok(()), |why| Err(failed(why)))
}
