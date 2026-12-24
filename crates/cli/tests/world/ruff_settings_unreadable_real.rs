// codechi:test zit
use super::approvals_repo::Repo;
use serde_json::Value;

fn fixture() -> Repo {
    let repo = Repo::new();
    repo.write("pyproject.toml", "[tool.ruff]\nextend = \"missing.toml\"\n[tool.ruff.lint]\nselect = [\"F401\"]\n");
    repo.write("own-settings.toml", "[lint]\nselect = [\"F401\"]\n");
    repo.write("a.py", "import os\n");
    repo.write("a.sh", "#!/bin/sh\necho $1\n");
    repo.write("tao.toml", r#"version = 1
[[rule]]
id = "own-ruff"
engine = "ruff"
check = "F401"
config = "own-settings.toml"
severity = "warning"
fix = "Remove unused imports."
[[rule]]
id = "shell-quote"
engine = "shellcheck"
check = "SC2086"
paths = ["**/*.sh"]
severity = "warning"
fix = "Quote the expansion."
"#);
    repo.git(&["add", "a.py", "a.sh", "pyproject.toml", "own-settings.toml", "tao.toml"]);
    repo
}

#[test]
fn check_fails_ruff_on_unreadable_project_chain_and_runs_other_engine() {
    let repo = fixture();
    let (exit, stdout, stderr) = repo.run(&["check", "--json"]);
    let report: Value = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}\n{stderr}"));
    assert_eq!(exit, 5, "{report}\n{stderr}");
    let failed = report["failed"].as_array().unwrap();
    let ruff = failed.iter().find(|entry| entry["rule"] == "own-ruff");
    assert!(ruff.is_some(), "{report}");
    let ruff = ruff.unwrap();
    assert_eq!(ruff["engine"], "ruff", "{report}");
    let why = ruff["stderr_tail"].as_str().unwrap();
    assert!(why.contains("missing.toml"), "{report}");
    let findings = report["findings"].as_array().unwrap();
    assert!(!findings.iter().any(|entry| entry["rule"] == "own-ruff" || entry["rule"] == "ruff-project"), "{report}");
    assert!(findings.iter().any(|entry| entry["rule"] == "shell-quote" && entry["engine"] == "shellcheck"), "{report}");
    assert!(!failed.iter().any(|entry| entry["rule"] == "shell-quote"), "{report}");
}

#[test]
fn rules_warns_once_with_check_why_and_keeps_listing_and_exit() {
    let repo = fixture();
    let (_, check_stdout, check_stderr) = repo.run(&["check", "--json"]);
    let report: Value = serde_json::from_str(&check_stdout)
        .unwrap_or_else(|e| panic!("{e}: {check_stdout}\n{check_stderr}"));
    let (exit, stdout, stderr) = repo.run(&["rules"]);
    let prefix = "cctao: warning: ruff project settings not read: ";
    let warnings: Vec<_> = stderr.lines().filter(|line| line.starts_with(prefix)).collect();
    assert_eq!(warnings.len(), 1, "{stderr}");
    let why = report["failed"].as_array().unwrap().iter()
        .find(|entry| entry["rule"] == "own-ruff" && entry["engine"] == "ruff")
        .and_then(|entry| entry["stderr_tail"].as_str());
    assert!(why.is_some(), "{report}");
    let why = why.unwrap();
    assert!(why.contains("missing.toml"), "{why}");
    assert_eq!(warnings[0], format!("{prefix}{why}"));
    for id in ["own-ruff", "shell-quote"] {
        assert!(stdout.lines().any(|line| line.trim_start().starts_with(&format!("{id}  "))), "{stdout}");
    }
    assert!(!stdout.lines().any(|line| line.trim_start().starts_with("ruff-project  ")), "{stdout}");
    repo.write("missing.toml", "[lint]\n");
    let (readable_exit, _, _) = repo.run(&["rules"]);
    assert_eq!(exit, readable_exit, "{stdout}\n{stderr}");
}
