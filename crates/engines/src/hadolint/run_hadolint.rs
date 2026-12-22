use super::{hadolint_cmd, hadolint_config, hadolint_vars, ignored_listed, is_dockerfile, not_listed};
use crate::check_run::check_run;
use crate::entry::{Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn run_hadolint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_dockerfile, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect(),
        host.only,
    )?;
    not_listed(include_str!("hadolint_codes.txt"), &rule.check)?;
    let (config, _empty) = match hadolint_config(folder, rule.config.as_deref(), &|path| path.is_file()) {
        Some(config) => {
            unignored(&config, folder)?;
            (config, None)
        }
        None => {
            let temp = TempFile::write(host.ports.files, "hadolint-config", "yaml", "{}\n").map_err(|err| failed(format!("cannot write the empty hadolint config: {err}")))?;
            (temp.path.clone(), Some(temp))
        }
    };
    let removed = hadolint_vars(std::env::vars_os().map(|(name, _)| name));
    let out = check_run(&hadolint_cmd(entry, &rule.check, &config, &kept, folder, &removed, host.ports), host, rule)?;
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}

fn unignored(config: &Path, folder: &Path) -> Result<(), Stop> {
    let name = config.strip_prefix(folder).unwrap_or(config).display().to_string();
    let text =
        std::fs::read_to_string(config).map_err(|err| failed(format!("hadolint config {name} cannot be read: {err}")))?;
    ignored_listed(&name, &text).map_or(Ok(()), |why| Err(failed(why)))
}
