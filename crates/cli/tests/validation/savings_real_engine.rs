//! Savings from a real ruff run in a throwaway repository and HOME.

use crate::cctao_env::cctao_env;
use crate::on_cctao_path::on_cctao_path;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;

const RULES: &str = r#"version = 1
[[rule]]
id = "unused-import"
engine = "ruff"
check = "F401"
severity = "error"
fix = "Remove the unused import."
"#;

#[test]
fn real_ruff_text_baseline_matches_json_or_reports_unavailable() {
    let repo = Repo::new();
    let home = TempHome::new();
    repo.write("tao.toml", RULES);
    repo.write("a.py", "import os\n");
    repo.commit("unused import");
    // Each session counts a run once, so a check meant to count afresh gets a session of its own.
    let session_env = |session: &str| {
        let mut env = cctao_env(None, home.path());
        env.push(("CODETEAM_SESSION".to_string(), session.to_string()));
        env
    };
    let text = run_clean(env!("CARGO_BIN_EXE_cctao"), &["check"], repo.path(), session_env("text-session"));
    let stdout = String::from_utf8(text.stdout).unwrap();
    if !on_cctao_path("ruff") {
        assert_eq!(text.code, Some(3), "{stdout}");
        assert!(!stdout.contains("[cctao] tokens saved"), "{stdout}");
        assert!(stdout.contains("not available: unused-import (ruff):"), "{stdout}");
        // An engine cctao did not find is left out of `engines`; with none left the text has no `engines:` line.
        assert!(!stdout.lines().any(|line| line.starts_with("engines:")), "{stdout}");
        let json = run_clean(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"], repo.path(), cctao_env(None, home.path()));
        let printed = String::from_utf8(json.stdout).unwrap();
        assert!(printed.contains(r#""engines":[]"#), "{printed}");
        return;
    }
    // The version is machine-specific, so it is read from the same ruff cctao runs, for this expected value only; for
    // ruff's `ruff X.Y.Z` output, word nth(1) is the same word engines' `version_word` takes.
    let probe = run_clean("ruff", &["--version"], repo.path(), cctao_env(None, home.path()));
    assert_eq!(probe.code, Some(0));
    let probe_stdout = String::from_utf8(probe.stdout).unwrap();
    let version = probe_stdout.split_whitespace().nth(1).expect("ruff version");
    assert!(stdout.lines().any(|line| line == format!("engines: ruff {version}")), "{stdout}");
    assert_eq!(text.code, Some(1), "{stdout}\n{}", String::from_utf8_lossy(&text.stderr));
    let line = stdout.lines().next().unwrap();
    assert!(line.starts_with("[cctao] tokens saved ≈ "), "{line}");
    assert!(line.contains("1 engine run(s)"), "{line}");
    let baseline: u64 = line.split_once(" tok (estimate)").unwrap().0.rsplit_once('≈').unwrap().1.trim().replace(',', "").parse().unwrap();
    assert!(baseline > 0, "{line}");
    let json = run_clean(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"], repo.path(), session_env("json-session"));
    assert_eq!(json.code, Some(1), "{}", String::from_utf8_lossy(&json.stderr));
    let printed = String::from_utf8(json.stdout.clone()).unwrap();
    assert!(printed.contains(&format!(r#""engines":[{{"engine":"ruff","version":"{version}"}}]"#)), "{printed}");
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(value["saved"]["engine_runs"], 1);
    assert_eq!(value["saved"]["baseline_tokens"], baseline);
    // The same check again in the same session and HOME, on unchanged files, is a repeat: it counts nothing.
    let log = home.path().join(".local/state/cctao/savings.jsonl");
    let logged = std::fs::read_to_string(&log).unwrap().lines().count();
    assert_eq!(logged, 2, "one log line per counted check");
    let repeat = run_clean(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"], repo.path(), session_env("json-session"));
    assert_eq!(repeat.code, Some(1), "{}", String::from_utf8_lossy(&repeat.stderr));
    let again: serde_json::Value = serde_json::from_slice(&repeat.stdout).unwrap();
    assert_eq!(again["saved"]["engine_runs"], 0);
    assert_eq!(again["saved"]["counted"], serde_json::json!([{ "rule": "unused-import", "engine": "ruff", "chars": 0 }]));
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 2, "a repeat writes no log line");
    assert!(home.path().join(".local/state/cctao/sessions/json-session.keys").is_file());
}
