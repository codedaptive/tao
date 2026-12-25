use super::{is_php_source, no_php_analysed, phpstan_config, repo_config};
use crate::is_file_at::is_file_at;
use crate::check_run::check_run;
use crate::entry::{entry_cmd, Entry, TempDir};
use crate::failed::failed;
use crate::file_or_noted::file_or_noted;
use crate::fits_or_stop::fits_or_stop;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

const NO_CONFIG_WHY: &str = "the rule names no config and its folder holds no phpstan.neon, phpstan.neon.dist or \
    phpstan.dist.neon, nor their dot-prefixed forms: cctao runs phpstan with the repository's own config";

pub(crate) fn run_phpstan(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_php_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let unread = RefCell::new(None);
    let is_file = |path: &Path| file_or_noted(is_file_at(host.ports.files, path), path, &unread);
    let config = repo_config(rule.config.as_deref(), folder, &is_file);
    if let Some(why) = unread.take() {
        return Err(failed(why));
    }
    let config = config.ok_or_else(|| Stop::NotAvailable { why: NO_CONFIG_WHY.to_string() })?;
    let text = phpstan_config(&config).map_err(|stderr| Stop::Failed { code: None, stderr })?;
    let temp = TempDir::write(host.ports.files, "phpstan", "cctao.neon", &text).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write the phpstan wrapper config: {err}"),
    })?;
    let mut cmd = entry_cmd(entry, OsStr::new(&rule.check), &[], None, folder, host.ports);
    let mut wrapper = OsString::from("--configuration=");
    wrapper.push(temp.path.join("cctao.neon"));
    cmd.args.extend([wrapper, OsString::from("--")]);
    cmd.args.extend(
        files
            .into_iter()
            .filter(|file| rule.applies(&RelPath::from_path(file)))
            .map(PathBuf::into_os_string),
    );
    fits_or_stop(&cmd)?;
    let ran = check_run(&cmd, host, rule);
    drop(temp);
    let out = ran?;
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    if let Some(stop) = no_php_analysed(&out).then(|| no_script(rule, &[])).flatten() {
        return Err(stop);
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
