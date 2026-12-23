// codechi:test rit
//! Unix integration test: the real CLI joins engines' version probe/ruff adapter and report serialization. run_check reports a
//! newer ruff as untested, and run_rules reaches version_at -> engines::version_in; both warn once per engine.
//! The external ruff is a child-PATH stub; git, rule files, source files and the cctao binary are real.

#![cfg(unix)]

use crate::newer_ruff_repo::Repo;
use serde_json::{json, Value};
use std::fs;

const WARNING: &str = concat!(
    "cctao: warning: ruff 0.18.0 is newer than cctao ", env!("CARGO_PKG_VERSION"),
    " was tested with (0.17); its findings may differ\n"
);

#[test]
fn check_runs_newer_ruff_and_reports_untested_with_one_warning() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    assert_eq!(output.code, Some(0), "stdout: {}; stderr: {}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report.get("engines"), Some(&json!([{"engine": "ruff", "version": "0.18.0", "tested": false}])), "{report}");
    assert_eq!(report.get("not_available"), Some(&json!([])), "{report}");
    assert_eq!(String::from_utf8(output.stderr).unwrap(), WARNING);
}

#[test]
fn rules_warns_once_for_newer_ruff_named_by_two_rules() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8(output.stderr).unwrap(), WARNING);
}

#[test]
fn rules_probes_each_engine_once_across_world_seams() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}

#[test]
fn check_probes_each_engine_once_across_world_seams() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}

#[test]
fn check_base_probes_each_engine_once_across_world_seams() {
    let repo = Repo::new();
    let add = repo.run("git", &["add", "tao.toml"]);
    assert_eq!(add.code, Some(0), "{}", String::from_utf8_lossy(&add.stderr));
    let commit = repo.run("git", &[
        "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
        "-c", "commit.gpgsign=false", "commit", "-q", "-m", "base",
    ]);
    assert_eq!(commit.code, Some(0), "{}", String::from_utf8_lossy(&commit.stderr));
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--base", "HEAD", "--json"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}
