use super::{config_silencer_why, go_patterns, golangci_lint_reads, holds_go};
use crate::entry::{run_plain_with, Entry, Plain};
use crate::failed::failed;
use crate::host::Host;
use crate::is_folder_at::is_folder_at;
use crate::reads_at::ReadsAt;
use crate::types::{Hit, Stop};
use crate::with_paths::with_paths;
use ports::{Cmd, Output, ProcError};
use rules::{RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn run_golangci_lint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = host.ports.files;
    let is_dir = |path: &RelPath| is_folder_at(files, &folder.join(path.as_str()));
    let packages = go_patterns(host.only, is_dir, |pattern| holds_go(folder, pattern, files));
    if !host.only.is_empty() && packages.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    let config = match &rule.config {
        Some(name) => Some(crate::joined_unless_rooted::joined_unless_rooted(folder, name)),
        None => {
            let at = ReadsAt {
                folder,
                top: folder,
                files: &[],
                fs: files,
                env: &|name| host.ports.vars.get(name).map(|v| v.to_string_lossy().into_owned()),
            };
            golangci_lint_reads(rule, &at).map_err(failed)?.into_iter().next()
        }
    };
    if let Some(path) = config {
        let name = path.strip_prefix(folder).unwrap_or(&path).display().to_string();
        let text = files.read_text(&path)
            .map_err(|err| failed(format!("golangci-lint config `{name}` cannot be read: {err}")))?;
        if let Some(why) = config_silencer_why(&name, &text, &rule.check) {
            return Err(failed(why));
        }
    }
    let plain = Plain {
        paths: (!packages.is_empty()).then_some(packages.as_slice()),
        place: &|_, cmd, batch| {
            let mut cmd = cmd.clone();
            if !packages.is_empty() {
                cmd.args.pop();
            }
            with_paths(&cmd, batch)
        },
    };
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        cmd.env.extend(
            [("GOTOOLCHAIN", "local"), ("GOPROXY", "off"), ("GOSUMDB", "off")]
                .map(|(name, value)| (OsString::from(name), OsString::from(value))),
        );
        cmd.env.extend(cmd.cwd.clone().map(|cwd| (OsString::from("PWD"), cwd.into_os_string())));
        cmd.env_remove.push(OsString::from("GOFLAGS"));
        (host.run)(&cmd)
    };
    run_plain_with(entry, rule, folder, &Host { run: &run, ..*host }, &plain)
}
