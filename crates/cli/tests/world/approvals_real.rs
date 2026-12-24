// codechi:test rit
//! ZIT: approval checks and loosening provenance through the built cctao on disposable git histories.

use serde_json::{json, Value};
use std::fs;

use super::approvals_repo::Repo;

const RULE: &str = r#"version = 1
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
"#;
const EXCEPTION: &str = r#"
[[exception]]
rule = "test-ratio"
path = "tests/a_tests.rs"
reason = "legacy"
approved = "Ana <ana@example.com>"
expires = "2099-12-31"
"#;

fn rules(by: Option<&str>, exception: bool) -> String {
    let mut text = RULE.to_string();
    if let Some(by) = by { text.push_str(&format!("\n[approvals]\nby = \"{by}\"\n")); }
    if exception { text.push_str(EXCEPTION); }
    text
}

fn base(repo: &Repo, by: Option<&str>) -> String {
    repo.write("tao.toml", &rules(by, false));
    repo.write("src/lib.rs", "base code\n");
    repo.write("tests/a_tests.rs", "base test\n");
    repo.commit("Base", "base@example.com", false)
}

fn add_exception(repo: &Repo, by: Option<&str>) {
    repo.write("tao.toml", &rules(by, true));
    repo.write("src/lib.rs", "base code\nadded code\n");
    repo.write("tests/a_tests.rs", "base test\none\ntwo\nthree\nfour\nfive\nsix\n");
}

fn check(repo: &Repo, base: &str, by: &str, why: Option<&str>) {
    let report = repo.json(&["check", "--base", base, "--json"]);
    assert_eq!(report["approvals"], json!({"by": by, "checked": true}));
    match why {
        Some(why) => {
            assert_eq!(report["unverified"], json!([{
                "rule": "test-ratio", "path": "tests/a_tests.rs", "what": null,
                "expires": "2099-12-31", "reason": "legacy", "approved": "Ana <ana@example.com>", "why": why
            }]));
            assert!(report["findings"].as_array().unwrap().iter().any(|f| f["rule"] == "test-ratio"));
            assert!(report["silenced"].as_array().unwrap().is_empty());
        }
        None => assert_eq!(report["unverified"], json!([])),
    }
}

fn loosened(repo: &Repo, base: &str) -> Vec<Value> {
    let result = repo.json(&["rules", "--loosened", "--base", base, "--json"]);
    let entries = result["loosened"].as_array().unwrap();
    assert_eq!(result["count"], entries.len());
    entries.clone()
}

fn entry<'a>(entries: &'a [Value], kind: &str) -> &'a Value {
    let found: Vec<_> = entries.iter().filter(|v| v["kind"] == kind).collect();
    assert_eq!(found.len(), 1, "{kind}: {entries:?}");
    found[0]
}

fn author_case(email: &str, why: Option<&str>) {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, Some("author"));
    let commit = repo.commit("Ana", email, false);
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], json!({"commit": commit, "author": format!("Ana <{email}>")}));
    assert_eq!(exception["approval"], why.map_or_else(|| "verified".to_owned(), |w| format!("not verified: {w}")));
    check(&repo, &base, "author", why);
}

macro_rules! row {
    ($name:ident, $fun:ident, $($arg:expr),+ $(,)?) => {
        #[test]
        fn $name() { $fun($($arg),+); }
    };
}
row!(author_approver_ignores_case, author_case, "ANA@example.com", None);
row!(
    author_other_is_unverified, author_case, "other@example.com",
    Some("author other@example.com is not the approver ana@example.com"),
);

fn invalid_base_case(base_text: &str) {
    let repo = Repo::new();
    repo.write("tao.toml", base_text);
    let base = repo.commit("Base", "base@example.com", false);
    repo.write("tao.toml", &rules(Some("author"), false));
    let (code, out, err) = repo.run(&["check", "--base", &base]);
    assert_eq!(code, 2, "stdout: {out}\nstderr: {err}");
    assert!(out.contains(&format!("{} (at {base})", repo.path())), "{out}");
}
row!(check_rejects_invalid_base_toml, invalid_base_case, "version = [\n");
row!(check_rejects_invalid_base_rule_file, invalid_base_case, "version = 2\n");

#[test]
fn working_tree_exception_is_not_committed() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, Some("author"));
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], Value::Null);
    assert_eq!(exception["why"], "not committed");
    assert_eq!(exception["approval"], "not verified: not committed");
    let (_, text, _) = repo.run(&["rules", "--loosened", "--base", &base]);
    assert!(text.lines().any(|line| line.contains("exception_added") && line.ends_with("  (not committed)")), "{text}");
    check(&repo, &base, "author", Some("not committed"));
    let report = repo.json(&["check", "--json"]);
    assert_eq!(report["approvals"], json!({"by": "author", "checked": false}));
    assert_eq!(report["unverified"], json!([]));
}

#[test]
fn side_branch_exception_names_its_own_commit() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    repo.git(&["checkout", "-q", "-b", "side"]);
    add_exception(&repo, Some("author"));
    let side = repo.commit("Ana", "ana@example.com", false);
    repo.git(&["checkout", "-q", "--detach", &base]);
    repo.git(&["merge", "-q", "--no-ff", "side", "-m", "merge side"]);
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], json!({"commit": side, "author": "Ana <ana@example.com>"}));
    assert_eq!(exception["approval"], "verified");
    check(&repo, &base, "author", None);
}

#[test]
fn removed_approvals_still_govern_the_change() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, None);
    repo.commit("Other", "other@example.com", false);
    let entries = loosened(&repo, &base);
    entry(&entries, "approvals_weakened");
    let approval = &entry(&entries, "exception_added")["approval"];
    assert_eq!(approval, "not verified: author other@example.com is not the approver ana@example.com");
    check(&repo, &base, "author", Some("author other@example.com is not the approver ana@example.com"));
}

#[test]
fn separate_loosenings_name_their_own_commits() {
    let repo = Repo::new();
    let base = base(&repo, None);
    let warning = RULE.replace("fix = ", "severity = \"warning\"\nfix = ");
    repo.write("tao.toml", &warning);
    let first = repo.commit("Ana", "ana@example.com", false);
    repo.write("tao.toml", &warning.replace("fix = ", "exclude = [\"gen/**\"]\nfix = "));
    let second = repo.commit("Ben", "ben@example.com", false);
    let entries = loosened(&repo, &base);
    assert_eq!(entries.len(), 2);
    assert_eq!(entry(&entries, "severity_lowered")["who"], json!({"commit": first, "author": "Ana <ana@example.com>"}));
    assert_eq!(entry(&entries, "exclude_added")["who"], json!({"commit": second, "author": "Ben <ben@example.com>"}));
    assert!(entry(&entries, "severity_lowered").get("approval").is_none());
    assert!(entry(&entries, "exclude_added").get("approval").is_none());
    let (_, text, _) = repo.run(&["rules", "--loosened", "--base", &base]);
    let by = |kind: &str, who: &str, commit: &str| {
        let tail = format!("  by {who} ({})", &commit[..12]);
        assert!(text.lines().any(|line| line.contains(kind) && line.ends_with(&tail)), "{text}");
    };
    by("severity_lowered", "Ana <ana@example.com>", &first);
    by("exclude_added", "Ben <ben@example.com>", &second);
}

fn edited_ast_grep_file_case(path: &str) {
    let repo = Repo::new();
    let text = format!(
        "version = 1\n[[rule]]\nid = \"shape\"\nengine = \"ast-grep\"\ncheck = \"{path}\"\nfix = \"fix\"\n"
    );
    repo.write("tao.toml", &text);
    repo.write("rules/x.yml", "id: shape\nrule:\n  pattern: old\n");
    let base = repo.commit("Base", "base@example.com", false);
    repo.write("rules/x.yml", "id: shape\nrule:\n  pattern: new\n");
    let changed = repo.commit("Ana", "ana@example.com", false);
    let entries = loosened(&repo, &base);
    assert_eq!(entries.len(), 1);
    let item = entry(&entries, "check_file_changed");
    assert_eq!(item["about"], "shape");
    assert_eq!(item["after"], path);
    assert_eq!(item["who"], json!({"commit": changed, "author": "Ana <ana@example.com>"}));
}
row!(edited_ast_grep_file_names_its_commit, edited_ast_grep_file_case, "rules/x.yml");
row!(edited_dot_prefixed_ast_grep_file_names_its_commit, edited_ast_grep_file_case, "./rules/x.yml");

fn signature_case(signed: bool, why: Option<&str>) {
    let repo = Repo::new();
    // `/` separators: a form both Windows OpenSSH and Git's MSYS ssh-keygen take.
    let key = repo.temp.0.join("signing_key").to_str().unwrap().replace('\\', "/");
    let key = key.as_str();
    repo.command("ssh-keygen", &["-q", "-t", "ed25519", "-N", "", "-f", key]);
    let pubkey = fs::read_to_string(format!("{key}.pub")).unwrap();
    let allowed = repo.temp.0.join("allowed_signers");
    fs::write(&allowed, format!("ana@example.com {}\n", pubkey.trim())).unwrap();
    fs::write(repo.home.join(".gitconfig"), format!(
        "[gpg]\n\tformat = ssh\n[user]\n\tsigningkey = {key}\n[gpg \"ssh\"]\n\tallowedSignersFile = {}\n",
        allowed.to_str().unwrap().replace('\\', "/"))).unwrap();
    let base = base(&repo, Some("signature"));
    add_exception(&repo, Some("signature"));
    repo.commit("Ana", "ana@example.com", signed);
    let entries = loosened(&repo, &base);
    let approval = why.map_or_else(|| "verified".to_owned(), |w| format!("not verified: {w}"));
    assert_eq!(entry(&entries, "exception_added")["approval"], approval);
    check(&repo, &base, "signature", why);
}
row!(signed_by_approver_is_verified, signature_case, true, None);
row!(unsigned_is_not_verified, signature_case, false, Some("no good signature"));
