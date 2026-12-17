// codechi:test rit
use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::check::Check;
use crate::engine_fields::engine_fields;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version::probed_version;
use crate::repo::Repo;

const RULE: &str = "doc-version";
const FIX: &str = "Raise the document version.";
const RULES: &str = r#"version = 1

[[rule]]
id = "doc-version"
engine = "git"
check = "change_adds"
paths = ["docs/**/*.md"]
severity = "error"
fix = "Raise the document version."
params = { changed = ["docs/**/*.md"], adds = ["^version: "] }
"#;

fn guide_repo() -> (Repo, String) {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("docs/GUIDE.md", "version: 1\n# Guide\n");
    let base = repo.commit("rules and guide");
    repo.write("docs/GUIDE.md", "version: 1\n# Guide\nStart here.\n");
    repo.commit("extend the guide without raising its version");
    (repo, base)
}

#[test]
fn a_change_without_its_added_line_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_change_without_its_added_line_is_reported_with_its_rule_place_fix_and_version",
        "rule doc-version (git, change_adds, docs/**/*.md, `^version: `); docs/GUIDE.md gains line 3 but keeps \
         version 1; `--base <base> --added-lines`; PATH is git's folder then the system folders (`cctao_path_for`)",
    );
    let (repo, base) = guide_repo();
    let args = ["check", "--base", base.as_str(), "--added-lines", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git"])));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["git"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "{:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "{:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "git");
    assert_eq!(f[0]["path"], "docs/GUIDE.md");
    assert_eq!(f[0]["line"], 3);
    assert_eq!(f[0]["fix"], FIX);
    assert_eq!(f[0]["what"], "changed since the base without adding a line matching ^version: ");
    let version = probed_version("git", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "git", "version": version }]), "{:#}", a.json);
}

#[test]
fn change_adds_without_base_is_not_available() {
    let mut check = Check::new(
        "change_adds_without_base_is_not_available",
        "rule doc-version (git, change_adds) over the same guide edit; no `--base`; PATH is git's folder then \
         the system folders (`cctao_path_for`)",
    );
    let (repo, _) = guide_repo();
    let args = ["check", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git"])));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "{:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "{:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "git".to_string())], "{:#}", a.json);
    assert_eq!(a.json["not_available"][0]["why"], "reports only what a change adds; run with --base");
}
