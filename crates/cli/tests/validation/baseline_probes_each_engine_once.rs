// codechi:test rit
use crate::newer_ruff_repo::Repo;
use std::fs;

#[test]
fn baseline_probes_each_engine_once_across_its_cases() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["baseline", "test", "--set", "house@1", "--json"]);
    assert!(output.code.is_some(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}
