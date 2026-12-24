use super::{go_patterns, holds_go};
use crate::is_folder_at::is_folder_at;
use crate::entry::{run_plain_with, Entry, Plain};
use crate::with_paths::with_paths;
use crate::host::Host;
use crate::types::{Hit, Stop};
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
