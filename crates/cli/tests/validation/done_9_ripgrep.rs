// codechi:test rit
use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::check::Check;
use crate::engine_fields::engine_fields;
use crate::engine_free_path::engine_free_path;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version::probed_version;
use crate::repo::Repo;
use crate::temp_home::TempHome;

const RULE: &str = "no-private-path";
const FIX: &str = "Link to a public document instead.";
const RULES: &str = r#"version = 1

[[rule]]
id = "no-private-path"
engine = "ripgrep"
check = "docs/private/"
paths = ["**/*.md", "**/*.rs"]
severity = "error"
fix = "Link to a public document instead."
"#;

fn ripgrep_repo() -> Repo {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("docs/GUIDE.md", "# Guide\nSee docs/private/notes.md for details.\n");
    repo.write("src/lib.rs", "pub fn one() {}\n");
    repo.commit("rules, guide and library");
    repo
}

#[test]
fn a_ripgrep_match_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_ripgrep_match_is_reported_with_its_rule_place_fix_and_version",
        "rule no-private-path (ripgrep, docs/private/) over Markdown and Rust; docs/GUIDE.md line 2 matches, \
         src/lib.rs does not; PATH is rg's folder then the system folders (`cctao_path_for`)",
    );
    let repo = ripgrep_repo();
    let args = ["check", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["rg"])));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["rg"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "{:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "{:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "ripgrep");
    assert_eq!(f[0]["path"], "docs/GUIDE.md");
    assert_eq!(f[0]["line"], 2);
    assert_eq!(f[0]["fix"], FIX);
    assert_eq!(f[0]["what"], "matches docs/private/: See docs/private/notes.md for details.");
    let version = probed_version("rg", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "ripgrep", "version": version }]), "{:#}", a.json);
}

#[test]
fn ripgrep_off_path_is_not_available() {
    let mut check = Check::new(
        "ripgrep_off_path_is_not_available",
        "rule no-private-path (ripgrep, docs/private/) over the same files; PATH holds git alone (`engine_free_path`)",
    );
    let repo = ripgrep_repo();
    let args = ["check", "--json"];
    let bin = TempHome::new();
    let a = cctao_with_path(&repo, &args, Some(&engine_free_path(bin.path())));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "{:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "{:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "ripgrep".to_string())], "{:#}", a.json);
}
