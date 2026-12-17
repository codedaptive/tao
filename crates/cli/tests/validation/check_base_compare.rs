// codechi:test rit
//! The two `--base` modes through the built binary and real ruff. A case that needs ruff records NOT RUN, with
//! cctao's own reason, when ruff is not on the PATH cctao gets (`absent_engine_reason`).

use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao;
use crate::cctao_env::cctao_env;
use crate::check::Check;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;
use procio::Output;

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

fn renamed_definition() -> (Repo, String) {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", "def helper():\n    pass\n\nhelper()\n");
    let base = repo.commit("base");
    repo.write("app.py", "def renamed():\n    pass\n\nhelper()\n");
    (repo, base)
}

#[test]
fn compare_reports_new_finding_on_unchanged_call() {
    let mut check = Check::new(
        "compare_reports_new_finding_on_unchanged_call",
        "app.py defining helper() and calling it at line 4 committed as the base, then helper renamed, the call \
         unchanged; rule undefined-name (ruff, F821); the plain compare (--base without --added-lines)",
    );
    let (repo, base) = renamed_definition();
    let args = ["check", "--base", base.as_str(), "--json"];
    let a = cctao(&repo, &args);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["ruff"], "undefined-name") {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "{:#}\n{}", a.json, a.stderr);
    let findings = a.findings();
    assert_eq!(findings.len(), 1, "{:#}", a.json);
    assert_eq!(findings[0]["rule"], "undefined-name");
    assert_eq!(findings[0]["path"], "app.py");
    assert_eq!(findings[0]["line"], 4);
}

#[test]
fn added_lines_omits_new_finding_on_unchanged_call() {
    let mut check = Check::new(
        "added_lines_omits_new_finding_on_unchanged_call",
        "app.py defining helper() and calling it at line 4 committed as the base, then helper renamed, the call \
         unchanged; rule undefined-name (ruff, F821); --base with --added-lines",
    );
    let (repo, base) = renamed_definition();
    let args = ["check", "--base", base.as_str(), "--added-lines", "--json"];
    let a = cctao(&repo, &args);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["ruff"], "undefined-name") {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 0, "{:#}\n{}", a.json, a.stderr);
    assert_eq!(a.findings().len(), 0, "{:#}", a.json);
}

#[test]
fn moved_existing_finding_is_not_reported_in_either_mode() {
    let mut check = Check::new(
        "moved_existing_finding_is_not_reported_in_either_mode",
        "app.py calling missing() at line 1 committed as the base, then a comment line inserted above the call; \
         rule undefined-name (ruff, F821); the plain compare and --added-lines",
    );
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", "missing()\n");
    let base = repo.commit("base");
    repo.write("app.py", "# inserted\nmissing()\n");
    for args in [
        vec!["check", "--base", base.as_str(), "--json"],
        vec!["check", "--base", base.as_str(), "--added-lines", "--json"],
    ] {
        let a = cctao(&repo, &args);
        check.saw_cctao(&args, a.code, &a.json);
        if let Some(why) = absent_engine_reason(&a, &["ruff"], "undefined-name") {
            check.not_run(why);
            return;
        }
        assert_eq!(a.code, 0, "{args:?}: {:#}\n{}", a.json, a.stderr);
        assert_eq!(a.findings().len(), 0, "{args:?}: {:#}", a.json);
    }
}

#[test]
fn failed_base_run_reports_commit_and_added_lines_next_step() {
    let mut check = Check::new(
        "failed_base_run_reports_commit_and_added_lines_next_step",
        "app.py calling missing() and a ruff.toml ruff rejects committed as the base, then ruff.toml fixed; rule \
         undefined-name (ruff, F821) with config ruff.toml; the plain compare, as text",
    );
    let repo = Repo::new();
    repo.write("tao.toml", &format!("{RULES}config = \"ruff.toml\"\n"));
    repo.write("ruff.toml", "invalid-key = true\n");
    repo.write("app.py", "missing()\n");
    let base = repo.commit("base with invalid ruff config");
    repo.write("ruff.toml", "line-length = 88\n");
    // The compare's text answer is not JSON, so ruff's presence is read from a plain check of the working tree.
    let probe = ["check", "--json"];
    let a = cctao(&repo, &probe);
    check.saw_cctao(&probe, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["ruff"], "undefined-name") {
        check.not_run(why);
        return;
    }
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
