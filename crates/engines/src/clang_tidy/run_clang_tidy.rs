use super::{clang_tidy_cmd, is_c_source, no_compile_database};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::fits_or_stop::fits_or_stop;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn run_clang_tidy(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_c_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept: Vec<PathBuf> =
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect();
    let cmd = clang_tidy_cmd(entry, &rule.check, rule.config.as_deref(), &kept, folder, host.ports);
    fits_or_stop(&cmd)?;
    let out = check_run(&cmd, host, rule)?;
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    if let Some(why) = no_compile_database(&out) {
        return Err(Stop::NotAvailable { why });
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
