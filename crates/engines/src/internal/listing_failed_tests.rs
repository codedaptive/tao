// codechi:test zut
use crate::listing_failed::listing_failed;
use crate::types::Stop;
use rules::{Engine, Rule};

#[test]
fn listing_failed_fails_a_non_git_rule_on_git_absent() {
    let missing = Stop::NotOnPath { program: "git".into() };
    let git_failed = Stop::Failed { code: Some(128), stderr: "fatal: x".into() };
    let unavailable = Stop::Failed { code: None, stderr: "version control unavailable".into() };
    for (name, engine, stop, expected) in [
        ("ruff, git absent", Engine::Ruff, &missing, &unavailable),
        ("git engine, git absent", Engine::Git, &missing, &missing),
        ("ruff, git failed", Engine::Ruff, &git_failed, &git_failed),
        ("git engine, git failed", Engine::Git, &git_failed, &git_failed),
    ] {
        assert_eq!(&listing_failed(&Rule::new("r", engine, "c"), stop), expected, "{name}");
    }
}
