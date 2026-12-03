//! `cctao_with_env`: runs the built `cctao` in a throwaway repository, in the clean environment plus the variables a
//! case adds, and reads its `--json` answer.

use serde_json::Value;

use crate::cctao::Answer;
use crate::env_with::env_with;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;

/// `cctao <args>` in `repo`, in `env_with(path, <a HOME made for this run>, vars)`. `path` replaces PATH whole. The
/// HOME is removed after the run, so no acceptance run sees the real HOME's ~/.config or ~/.local. Panics when the
/// answer is not the report's JSON with `exit` (the process's exit code) and a `next` step.
pub fn cctao_with_env(repo: &Repo, args: &[&str], path: Option<&str>, vars: &[(String, String)]) -> Answer {
    let home = TempHome::new();
    let out = run_clean(env!("CARGO_BIN_EXE_cctao"), args, repo.path(), env_with(path, home.path(), vars));
    let code = out.code.expect("cctao ended by a signal");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "cctao {args:?} printed no JSON ({e}); exit {code}\nstdout: {}\nstderr: {stderr}",
            String::from_utf8_lossy(&out.stdout)
        )
    });
    assert_eq!(json["exit"], code, "the JSON's exit is the process's exit code: {json:#}");
    assert!(
        json["next"].as_str().is_some_and(|s| !s.is_empty()),
        "every answer names the next step (mission 7): {json:#}"
    );
    Answer { code, json, stderr }
}
