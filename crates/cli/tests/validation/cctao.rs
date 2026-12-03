//! Runs the built `cctao` in a throwaway repository and reads its `--json` answer (SPEC-cli WO-cli-3: the report, plus
//! `exit` and `next`; nothing else on stdout).

use serde_json::Value;

use crate::cctao_with_env::cctao_with_env;
use crate::repo::Repo;

pub struct Answer {
    pub code: i32,
    pub json: Value,
    pub stderr: String,
}

impl Answer {
    /// The kept findings.
    pub fn findings(&self) -> &Vec<Value> {
        self.json["findings"]
            .as_array()
            .unwrap_or_else(|| panic!("no findings list in {:#}", self.json))
    }

    /// The (path, line) of each kept finding, sorted.
    pub fn places(&self) -> Vec<(String, u64)> {
        let mut places: Vec<(String, u64)> = self
            .findings()
            .iter()
            .map(|f| (f["path"].as_str().unwrap_or("").to_string(), f["line"].as_u64().unwrap_or(0)))
            .collect();
        places.sort();
        places
    }
}

/// `cctao <args>` in `repo`, in the clean environment with a HOME made for this run (`cctao_env`).
pub fn cctao(repo: &Repo, args: &[&str]) -> Answer {
    cctao_with_path(repo, args, None)
}

/// As `cctao`, with PATH replaced whole. Each run gets its own HOME folder (empty, except on Windows, where it holds
/// the known folders `TempHome` makes), removed after it: no acceptance run sees the real HOME's ~/.config or ~/.local.
pub fn cctao_with_path(repo: &Repo, args: &[&str], path: Option<&str>) -> Answer {
    cctao_with_env(repo, args, path, &[])
}
