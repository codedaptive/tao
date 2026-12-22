// codechi:test rit
use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::check::Check;
use crate::engine_fields::engine_fields;
use crate::probed_version::probed_version;
use crate::repo::Repo;

const RULE: &str = "md-line-refs";
const FIX: &str = "Point the reference at an existing line.";
const RULES: &str = r#"version = 1

[[rule]]
id = "md-line-refs"
engine = "git"
check = "line_refs"
paths = ["**/*.md"]
severity = "error"
fix = "Point the reference at an existing line."
params = { extensions = ["rs", "md"] }
"#;

#[test]
fn a_line_ref_past_the_end_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_line_ref_past_the_end_is_reported_with_its_rule_place_fix_and_version",
        "rule md-line-refs (git, line_refs, extensions rs and md); docs/NOTES.md cites lines 2 and 9 of the \
         three-line src/lib.rs; no `--base`; PATH is git's and rg's folders then the system folders (`cctao_path_for`)",
    );
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\npub fn three() {}\n");
    repo.write("docs/NOTES.md", "See src/lib.rs:2\nSee src/lib.rs:9\n");
    repo.commit("rules, library and references");
    let args = ["check", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git", "rg"])));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["git", "rg"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "{:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "{:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "git");
    assert_eq!(f[0]["path"], "docs/NOTES.md");
    assert_eq!(f[0]["line"], 2);
    assert_eq!(f[0]["fix"], FIX);
    assert_eq!(f[0]["what"], "src/lib.rs:9: past the end of src/lib.rs (3 lines)");
    let version = probed_version("git", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "git", "version": version }]), "{:#}", a.json);
}
