//! `probed_version`: an engine's version as cctao reports it, read in the test because the version is machine-specific
//! and so cannot be written into the expected value.

use std::path::Path;

use crate::env::cctao_env;
use crate::read_version::read_version;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;

/// The version `<program> <args>` prints on stdout, run in `dir` in the environment cctao gets, `args` being the
/// engine's own version probe (engines' `VersionProbe`), read by `read_version`.
///
/// Panics when the probe exits other than 0 (markdownlint-cli2's `--help` aside, which exits 2) or prints no version
/// that starts with an ASCII digit; the message holds the call, its exit code, its stdout and its stderr.
pub fn probed_version(program: &str, args: &[&str], dir: &Path) -> String {
    let home = TempHome::new();
    let probe = run_clean(program, args, dir, cctao_env(None, home.path()));
    let stdout = String::from_utf8_lossy(&probe.stdout).to_string();
    let call = format!("{program} {}", args.join(" "));
    let stderr = String::from_utf8_lossy(&probe.stderr);
    let said = format!("{call}: exit {:?}\nstdout: {stdout}\nstderr: {stderr}", probe.code);
    let name = Path::new(program).file_name().and_then(|name| name.to_str()).unwrap_or(program);
    if name != "markdownlint-cli2" {
        assert_eq!(probe.code, Some(0), "{said}");
    }
    read_version(program, &stdout).unwrap_or_else(|| panic!("no version in {said}"))
}
