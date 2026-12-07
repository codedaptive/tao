//! `probed_version`: an engine's version as cctao reports it, read in the test because the version is machine-specific
//! and so cannot be written into the expected value.

use std::path::Path;

use crate::probed_version_with::probed_version_with;

/// The version `<program> <args>` prints on stdout, run in `dir` in the environment cctao gets, `args` being the
/// engine's own version probe (engines' `VersionProbe`), read by `read_version`.
///
/// Panics when the probe exits other than 0 (markdownlint-cli2's `--help` aside, which exits 2) or prints no version
/// that starts with an ASCII digit; the message holds the call, its exit code, its stdout and its stderr.
pub fn probed_version(program: &str, args: &[&str], dir: &Path) -> String {
    probed_version_with(program, args, dir, None, &[])
}
