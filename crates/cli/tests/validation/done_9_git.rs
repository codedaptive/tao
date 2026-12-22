// codechi:test rit

use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::check::Check;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version::probed_version;
use crate::repo::Repo;
use crate::temp_home::TempHome;
use crate::cctao::{cctao_with_path, Answer};
use crate::cctao_path_for::cctao_path_for;
use crate::engine_fields::engine_fields;

const RULE: &str = "test-ratio";
const FIX: &str = "Balance the change.";

const RULES: &str = r#"version = 1

[[rule]]
id = "test-ratio"
engine = "git"
check = "test_ratio"
severity = "error"
fix = "Balance the change."

[rule.params]
max_ratio = 2
floor = 50
test_paths = ["tests/**"]
"#;

/// `n` numbered lines, each ending in a newline.
fn lines(n: usize, word: &str) -> String {
    (1..=n).map(|i| format!("// {word} {i}\n")).collect()
}

fn ratio_repo(rules: &str) -> (Repo, String) {
    let repo = Repo::new();
    repo.write("tao.toml", rules);
    let base = repo.commit("rules");
    repo.write("src/lib.rs", &lines(10, "code"));
    repo.write("tests/lib_test.rs", &lines(60, "test"));
    repo.commit("code and test");
    (repo, base)
}

#[test]
fn a_git_ratio_finding_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_git_ratio_finding_is_reported_with_its_rule_place_fix_and_version",
        "rule test-ratio (git, test_ratio, max_ratio 2, floor 50, tests/**); the change past the base adds 10 lines \
         to src/lib.rs and 60 to tests/lib_test.rs; `--base <base>`; PATH is git's folder then the system folders \
         (`cctao_path_for`)",
    );
    let (repo, base) = ratio_repo(RULES);
    let args = ["check", "--base", base.as_str(), "--added-lines", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git"])));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["git"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a quality error is the refusal (S-15): {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "one finding for the whole change: {:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "git");
    assert_eq!(f[0]["path"], "tests/lib_test.rs");
    assert_eq!(f[0]["line"], 1);
    assert!(f[0].get("col").is_none(), "a ratio finding has no column: {:#}", f[0]);
    assert_eq!(f[0]["fix"], FIX);
    let version = probed_version("git", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "git", "version": version }]), "{:#}", a.json);
}

fn check_without_git(check: &mut Check, rules: &str) -> Answer {
    let (repo, _) = ratio_repo(rules);
    let no_git = TempHome::new();
    let rules = repo.path().join("tao.toml").display().to_string();
    let args = ["check", "--rules", rules.as_str(), "--json"];
    let a = cctao_with_path(&repo, &args, Some(&no_git.path().display().to_string()));
    check.saw_cctao(&args, a.code, &a.json);
    a
}

#[test]
fn git_off_path_leaves_the_git_rule_not_available() {
    let mut check = Check::new(
        "git_off_path_leaves_the_git_rule_not_available",
        "With an empty PATH and no base, test-ratio is not available because git is missing (exit 3); install git next.",
    );
    let a = check_without_git(&mut check, RULES);
    assert_eq!(a.code, 3, "{:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "{:#}", a.json);
    assert_eq!(a.json["failed"], json!([]));
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "git".to_string())], "{:#}", a.json);
    assert_eq!(a.json["not_available"][0]["why"], "git not found on PATH");
    assert_eq!(a.json["next"], "install git (or run without those rules)");
}

#[test]
fn git_off_path_fails_a_listing_rule_beside_the_git_rule() {
    const RIPGREP: &str = r#"
[[rule]]
id = "no-private-path"
engine = "ripgrep"
check = "docs/private/"
paths = ["**/*.rs"]
severity = "error"
fix = "Link to a public document instead."
"#;
    let mut check = Check::new(
        "git_off_path_fails_a_listing_rule_beside_the_git_rule",
        "With an empty PATH and no base, the failed repository listing for no-private-path (exit 5) takes precedence \
         over test-ratio being not available (exit 3).",
    );
    let a = check_without_git(&mut check, &format!("{RULES}{RIPGREP}"));
    assert_eq!(a.code, 5, "a failed listing fails the rule: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "git".to_string())], "{:#}", a.json);
    assert_eq!(
        a.json["failed"],
        json!([{
            "rule": "no-private-path", "engine": "ripgrep", "code": null, "stderr_tail": "version control unavailable"
        }]),
        "{:#}",
        a.json
    );
}
