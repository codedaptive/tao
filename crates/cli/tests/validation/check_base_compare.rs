//! The two `--base` modes through the built binary and real ruff.

use crate::cctao::cctao;
use crate::cctao_env::cctao_env;
use crate::on_cctao_path::on_cctao_path;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;
use procio::Output;
use serde_json::Value;

const RULES: &str = r#"version = 1
[[rule]]
id = "undefined-name"
engine = "ruff"
check = "F821"
severity = "error"
fix = "Define the name."
"#;

fn run(repo: &Repo, args: &[&str]) -> Output {
    let home = TempHome::new();
    run_clean(env!("CARGO_BIN_EXE_cctao"), args, repo.path(), cctao_env(None, home.path()))
}

fn ruff_available(repo: &Repo) -> bool {
    if on_cctao_path("ruff") {
        return true;
    }
    let answer = cctao(repo, &["check", "--json"]);
    assert_eq!(answer.code, 3, "{:#}", answer.json);
    assert!(answer.json["not_available"].as_array().unwrap().iter().any(|item| item["rule"] == "undefined-name"));
    false
}

fn renamed_definition() -> (Repo, String) {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", "def helper():\n    pass\n\nhelper()\n");
    let base = repo.commit("base");
    repo.write("app.py", "def renamed():\n    pass\n\nhelper()\n");
    (repo, base)
}

fn json_check(repo: &Repo, args: &[&str], code: i32) -> Value {
    let out = run(repo, args);
    assert_eq!(out.code, Some(code), "stdout: {}\nstderr: {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn compare_reports_new_finding_on_unchanged_call() {
    let (repo, base) = renamed_definition();
    if !ruff_available(&repo) { return; }
    let json = json_check(&repo, &["check", "--base", &base, "--json"], 1);
    let findings = json["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{json:#}");
    assert_eq!(findings[0]["rule"], "undefined-name");
    assert_eq!(findings[0]["path"], "app.py");
    assert_eq!(findings[0]["line"], 4);
}

#[test]
fn added_lines_omits_new_finding_on_unchanged_call() {
    let (repo, base) = renamed_definition();
    if !ruff_available(&repo) { return; }
    let json = json_check(&repo, &["check", "--base", &base, "--added-lines", "--json"], 0);
    assert_eq!(json["findings"].as_array().unwrap().len(), 0, "{json:#}");
}

#[test]
fn moved_existing_finding_is_not_reported_in_either_mode() {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", "missing()\n");
    let base = repo.commit("base");
    repo.write("app.py", "# inserted\nmissing()\n");
    if !ruff_available(&repo) { return; }
    for args in [
        vec!["check", "--base", base.as_str(), "--json"],
        vec!["check", "--base", base.as_str(), "--added-lines", "--json"],
    ] {
        let json = json_check(&repo, &args, 0);
        assert_eq!(json["findings"].as_array().unwrap().len(), 0, "{args:?}: {json:#}");
    }
}

#[test]
fn failed_base_run_reports_commit_and_added_lines_next_step() {
    let repo = Repo::new();
    repo.write("tao.toml", &format!("{RULES}config = \"ruff.toml\"\n"));
    repo.write("ruff.toml", "invalid-key = true\n");
    repo.write("app.py", "missing()\n");
    let base = repo.commit("base with invalid ruff config");
    repo.write("ruff.toml", "line-length = 88\n");
    if !ruff_available(&repo) { return; }
    let out = run(&repo, &["check", "--base", &base]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.code, Some(5), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("undefined-name"), "{stdout}");
    assert!(format!("{stdout}\n{stderr}").contains(&format!("on the base {base}:")), "stdout: {stdout}\nstderr: {stderr}");
    assert_eq!(stdout.lines().last(), Some("next: see the engine output above; --added-lines checks the change without running the base"));
}

#[test]
fn added_lines_without_base_is_usage_error() {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", "missing()\n");
    repo.commit("base");
    let out = run(&repo, &["check", "--added-lines"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.code, Some(2), "stdout: {stdout}\nstderr: {stderr}");
    assert!(format!("{stdout}\n{stderr}").contains("--added-lines needs --base <rev>"), "stdout: {stdout}\nstderr: {stderr}");
}
