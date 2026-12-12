//! `run_golangci_lint`: golangci-lint's flow for one rule, the standard flow with Go kept local, narrowed to the Go
//! packages holding the paths a check is given.

use super::{go_patterns, holds_go};
use crate::entry::{run_plain, Entry};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::Path;

/// `run_plain` over a host whose `run` gives every command, before `host.run` runs it, the environment
/// GOTOOLCHAIN=local (go downloads no toolchain), GOPROXY=off (no module), GOSUMDB=off (no checksum lookup) and
/// PWD=<the command's folder> (golangci-lint makes its paths from $PWD, not from the real folder), and removes the
/// inherited GOFLAGS (a caller's `-mod=mod` would let go rewrite the checked go.mod and go.sum; without it go reads
/// vendor/ or runs readonly). `on_path`, `raw_chars`, `base` and `only` are `host`'s.
///
/// With `host.only` non-empty the run is narrowed: the trailing `./...` of the check run is replaced by `go_patterns`
/// for the paths (`./<folder>` for the package holding a file, `./<folder>/...` for a folder given), a folder told
/// from a file on disk and each pattern kept only when it matches a Go file (`holds_go`). When no pattern is kept, no
/// Go file lies under the paths: the rule is `Stop::NoFiles` with `NO_FILE_UNDER_PATHS_WHY` and nothing runs.
pub(crate) fn run_golangci_lint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let is_dir = |path: &RelPath| folder.join(path.as_str()).is_dir();
    let packages = go_patterns(host.only, is_dir, |pattern| holds_go(folder, pattern));
    if !host.only.is_empty() && packages.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        if !packages.is_empty() && cmd.args.last().is_some_and(|arg| arg == "./...") {
            cmd.args.pop();
            cmd.args.extend(packages.iter().cloned());
        }
        cmd.env.extend(
            [("GOTOOLCHAIN", "local"), ("GOPROXY", "off"), ("GOSUMDB", "off")]
                .map(|(name, value)| (OsString::from(name), OsString::from(value))),
        );
        cmd.env.extend(cmd.cwd.clone().map(|cwd| (OsString::from("PWD"), cwd.into_os_string())));
        cmd.env_remove.push(OsString::from("GOFLAGS"));
        (host.run)(&cmd)
    };
    run_plain(entry, rule, folder, &Host { run: &run, on_path: host.on_path, raw_chars: host.raw_chars, skipped: host.skipped, base: host.base, only: host.only })
}
