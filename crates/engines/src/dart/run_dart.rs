use super::{
    kind_of, lint_enabled, missing_packages, options_files, options_suppression, probe_files, pubspec_root, CheckKind,
    ProbeDir,
};
use crate::is_file_at::is_file_at;
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, narrow_cmd, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::repo_top::repo_top;
use crate::types::{Hit, Stop};
use crate::unreadable_why::unreadable_why;
use crate::with_paths::with_paths;
use rules::Rule;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(crate) fn run_dart(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let top = repo_top(folder, host.ports)?;
    let root = pubspec_root(folder, &top, host.ports.files)?.ok_or_else(|| Stop::NotAvailable {
        why: "no pubspec.yaml at or above the rule file's folder: dart analyze checks a Dart package, and cctao runs it only in one".into(),
    })?;
    let chains = options_files(folder, &top, &root, host.ports.files)?;
    if let Some(stop) = chains.iter().find_map(|chain| options_suppression(chain)) {
        return Err(stop);
    }
    if probed(entry, &rule.check, host)? == CheckKind::Lint {
        if let Some(stop) = lint_stop(&chains, &rule.check) {
            return Err(stop);
        }
    }
    let cmd = entry_cmd(entry, OsStr::new(&rule.check), &[], None, folder, host.ports);
    let (cmd, paths) = narrow_cmd(entry, cmd, folder, host.only, host.ports.files);
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|_, out| {
        let config = root.join(".dart_tool").join("package_config.json");
        let present = is_file_at(host.ports.files, &config).map_err(|err| failed(unreadable_why(&config, &err)))?;
        if let Some(stop) = missing_packages(out, present) {
            return Err(stop);
        }
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    })?;
    Ok(batches.into_iter().flatten().collect())
}

fn probed(entry: &Entry, check: &str, host: &Host) -> Result<CheckKind, Stop> {
    let probe = ProbeDir::new(&probe_files(check), host.ports.files).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot make a folder for dart's probe: {err}"),
    })?;
    kind_of(&ran(&entry_cmd(entry, OsStr::new(""), &[], None, &probe.path, host.ports), host)?, check)
}

fn lint_stop(chains: &[Vec<(PathBuf, String)>], lint: &str) -> Option<Stop> {
    let place = match chains.iter().find(|chain| !lint_enabled(chain, lint)) {
        Some(chain) => chain.last().map_or(String::new(), |(file, _)| format!("{} does not enable", file.display())),
        None if chains.is_empty() => "no analysis_options.yaml governs the rule's folder, so nothing enables".into(),
        None => return None,
    };
    Some(Stop::NotAvailable {
        why: format!("{place} the lint `{lint}`: dart runs a lint only where analysis_options.yaml enables it"),
    })
}
