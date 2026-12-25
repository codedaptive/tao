use super::{actionlint_config, config_suppression, integration_args, is_workflow};
use crate::is_file_at::is_file_at;
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, Entry};
use crate::failed::failed;
use crate::file_or_noted::file_or_noted;
use crate::host::Host;
use crate::no_script::no_script;
use crate::null_device_str::NULL_DEVICE;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::with_paths::with_paths;
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn run_actionlint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_workflow, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let files = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    let top = repo_top(folder, host.ports)?;
    let unread = RefCell::new(None);
    let is_file = |path: &Path| file_or_noted(is_file_at(host.ports.files, path), path, &unread);
    let config = actionlint_config(rule.config.as_deref(), folder, &top, &is_file);
    if let Some(why) = unread.take() {
        return Err(failed(why));
    }
    if let Some(path) = &config {
        let text = host.ports.files.read_text(path).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read the actionlint config {}: {err}", path.display()),
        })?;
        if let Some(stop) = config_suppression(path, &text) {
            return Err(stop);
        }
    }
    let (needs, integrations) = integration_args(&rule.check);
    if let Some(program) = needs.filter(|program| !(host.on_path)(program)) {
        return Err(Stop::NotOnPath { program: program.to_string() });
    }
    let mut cmd = entry_cmd(entry, OsStr::new(""), &[], None, folder, host.ports);
    let mut config_arg = OsString::from("-config-file=");
    config_arg.push(config.as_deref().unwrap_or(Path::new(NULL_DEVICE)));
    cmd.args.push(config_arg);
    cmd.args.extend(integrations.map(OsString::from));
    cmd.args.push(OsString::from("--"));
    cmd.env_remove.push(OsString::from("SHELLCHECK_OPTS"));
    let paths: Vec<_> = files.into_iter().map(PathBuf::into_os_string).collect();
    let read = |_: &[OsString], out: &ports::Output| {
        if let Some(said) = (entry.unknown)(out, &rule.check) {
            return Err(Stop::UnknownCheck { said });
        }
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    };
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &read)?;
    Ok(batches.into_iter().flatten().collect())
}
