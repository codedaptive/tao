//! `probed_version_with`: an engine's version as cctao reports it, probed in the same PATH and variables a case gave
//! cctao, so the probe finds what cctao found (on Windows, Swift's runtime folders and SDKROOT).

use std::path::Path;

use crate::env::cctao_env;
use crate::read_version::read_version;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;

/// The version `<program> <args>` prints on stdout, run in `dir` in `cctao_env(path, <a HOME made for this run>)`
/// with each of `vars` set over it, as `cctao_with_env` builds it: an entry whose name `vars` gives is dropped, then
/// `vars` is added. `path` replaces PATH whole. `args` is the engine's own version probe (engines' `VersionProbe`);
/// the version is read by `read_version`.
///
/// Panics when the probe exits other than 0 (markdownlint-cli2's `--help` aside, which exits 2) or prints no version
/// that starts with an ASCII digit; the message holds the call, its exit code, its stdout and its stderr.
pub fn probed_version_with(
    program: &str,
    args: &[&str],
    dir: &Path,
    path: Option<&str>,
    vars: &[(String, String)],
) -> String {
    let home = TempHome::new();
    let mut env: Vec<(String, String)> =
        cctao_env(path, home.path()).into_iter().filter(|(k, _)| !vars.iter().any(|(key, _)| key == k)).collect();
    env.extend(vars.iter().cloned());
    let probe = run_clean(program, args, dir, env);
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
