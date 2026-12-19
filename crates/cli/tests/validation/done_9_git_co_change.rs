// codechi:test rit
//! Done 9 (git co_change) (SPEC-engines-common Done 9, SPEC-scripted-checks WO-engines-co-change): a rule naming the
//! check reports a change that touches a file matching `changed` and none matching `with`, with its rule, its place and
//! its fix text, and the report lists git's version; the same change touching both is clean; with no `--base` the rule
//! is not available (exit 3). One rule, `engine = "git"`, `check = "co_change"`, with `changed = ["src/lib.rs"]` and
//! `with = ["docs/INTERFACE.md"]`. Each case makes its own repository: the base commit holds the rule file,
//! src/lib.rs (two lines) and docs/INTERFACE.md; the next commit appends a third line to src/lib.rs, and in the clean
//! case edits docs/INTERFACE.md too. The finding sits on src/lib.rs at its first added line, 3. Every case runs
//! `cctao check` with PATH the folder that gives it git (`cctao_path_for`) then the system folders, so cctao runs the
//! first git on the PATH `probed_version` uses. Only when git is not on the PATH `cctao` gets (`on_cctao_path`, which
//! runs nothing) is the reported case NOT RUN, with `cctao`'s reason, never PASS.

use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::check::Check;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version::probed_version;
use crate::repo::Repo;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::engine_fields::engine_fields;

const RULE: &str = "interface-doc";
const FIX: &str = "Update docs/INTERFACE.md to match the public surface you changed.";

const RULES: &str = r#"version = 1

[[rule]]
id = "interface-doc"
engine = "git"
check = "co_change"
severity = "error"
fix = "Update docs/INTERFACE.md to match the public surface you changed."
params = { changed = ["src/lib.rs"], with = ["docs/INTERFACE.md"] }
"#;

/// A repository whose base commit holds the rule file, src/lib.rs and docs/INTERFACE.md, and whose next commit adds a
/// third line to src/lib.rs and, when `with_doc`, a line to docs/INTERFACE.md; with the base commit's id.
fn change_repo(with_doc: bool) -> (Repo, String) {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    repo.write("docs/INTERFACE.md", "# Interface\n");
    let base = repo.commit("rules, code and its doc");
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\npub fn three() {}\n");
    if with_doc {
        repo.write("docs/INTERFACE.md", "# Interface\n\n`three`\n");
    }
    repo.commit("a change to the public surface");
    (repo, base)
}

#[test]
fn a_co_change_without_its_pair_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_co_change_without_its_pair_is_reported_with_its_rule_place_fix_and_version",
        "rule interface-doc (git, co_change, changed [src/lib.rs], with [docs/INTERFACE.md]); the change past the base \
         adds line 3 to src/lib.rs only; `--base <base>`; PATH is git's folder then the system folders \
         (`cctao_path_for`)",
    );
    let (repo, base) = change_repo(false);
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
    assert_eq!(f[0]["path"], "src/lib.rs");
    assert_eq!(f[0]["line"], 3);
    assert_eq!(f[0]["fix"], FIX);
    // The spec fixes the text up to the with globs, not how several of them are joined.
    let what = f[0]["what"].as_str().unwrap_or_else(|| panic!("no what: {:#}", f[0]));
    let opening = "1 file(s) matching changed changed since the base (src/lib.rs), and no file matching with did (";
    assert!(what.starts_with(opening), "{what}");
    assert!(what.contains("docs/INTERFACE.md"), "{what}");
    let version = probed_version("git", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "git", "version": version }]), "{:#}", a.json);
}

#[test]
fn a_co_change_with_its_pair_is_clean() {
    let mut check = Check::new(
        "a_co_change_with_its_pair_is_clean",
        "rule interface-doc (git, co_change) as above; the change past the base edits src/lib.rs and \
         docs/INTERFACE.md; `--base <base>`; PATH is git's folder then the system folders (`cctao_path_for`)",
    );
    let (repo, base) = change_repo(true);
    let args = ["check", "--base", base.as_str(), "--added-lines", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git"])));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 0, "a change with its pair is clean: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert!(not_available_pairs(&a).is_empty(), "every rule ran: {:#}", a.json);
}

#[test]
fn co_change_without_base_is_not_available() {
    let mut check = Check::new(
        "co_change_without_base_is_not_available",
        "rule interface-doc (git, co_change) as above; the change edits src/lib.rs only; no `--base`; PATH is git's \
         folder then the system folders (`cctao_path_for`)",
    );
    let (repo, _) = change_repo(false);
    let args = ["check", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["git"])));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "git".to_string())], "{:#}", a.json);
    // rules' ONLY_WITH_BASE_WHY.
    let why = a.json["not_available"].as_array().and_then(|list| list.iter().find(|n| n["rule"] == RULE));
    assert_eq!(why.map(|n| &n["why"]), Some(&json!("reports only what a change adds; run with --base")), "{:#}", a.json);
}
