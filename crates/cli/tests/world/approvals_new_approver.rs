// codechi:test zut
//! zone integration test: changing only an existing exception's approver on real git histories.

use serde_json::json;

use super::approvals_repo::Repo;

const RULES: &str = r#"version = 1
[[rule]]
id = "test-ratio"
engine = "git"
check = "test_ratio"
paths = ["src/**", "tests/**"]
fix = "Balance the change."
only_with_base = true
[rule.params]
max_ratio = 1.5
floor = 1
test_paths = ["tests/**"]
[approvals]
by = "author"
[[exception]]
rule = "test-ratio"
path = "tests/a_tests.rs"
reason = "legacy"
approved = "Ann <ann@example.com>"
expires = "2099-12-31"
"#;

fn approver_swap(author: &str, email: &str, why: Option<&str>) {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("src/lib.rs", "base code\n");
    repo.write("tests/a_tests.rs", "base test\n");
    let base = repo.commit("Ann", "ann@example.com", false);
    repo.write("tao.toml", &RULES.replace("Ann <ann@example.com>", "Bob <bob@example.com>"));
    repo.commit(author, email, false);

    let loosened = repo.json(&["rules", "--loosened", "--base", &base, "--json"]);
    let entries = loosened["loosened"].as_array().unwrap();
    assert!(entries.iter().all(|entry| entry["kind"] != "exception_added" && entry["kind"] != "expiry_later"));

    let report = repo.json(&["check", "--base", &base, "--json"]);
    assert_eq!(report["approvals"], json!({"by": "author", "checked": true}));
    let expected = match why {
        Some(why) => json!([{
            "rule": "test-ratio", "path": "tests/a_tests.rs", "what": null,
            "expires": "2099-12-31", "reason": "legacy", "approved": "Bob <bob@example.com>", "why": why
        }]),
        None => json!([]),
    };
    assert_eq!(report["unverified"], expected);
}

macro_rules! row {
    ($name:ident, $author:expr, $email:expr, $why:expr) => {
        #[test]
        fn $name() { approver_swap($author, $email, $why); }
    };
}
row!(
    carol_swaps_approver_unverified, "Carol", "carol@example.com",
    Some("author carol@example.com is not the approver bob@example.com")
);
row!(bob_swaps_own_approval_verified, "Bob", "bob@example.com", None);
