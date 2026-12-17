// codechi:test zit
//! Done 9 (RuboCop) (SPEC-engines-common Done 9): a rule naming the engine reports a known violation, in a file the
//! test made, with its rule, its place and its fix text, and the report lists the engine's version; with the engine
//! off the PATH, the same rule reports "not available" (exit 3). One rule, `engine = "rubocop"`,
//! `check = "Lint/UselessAssignment"`, under rubocop's stock config (the repository has no .rubocop.yml); example.rb
//! assigns a local it never reads on line 4, clean.rb assigns none. cctao runs with PATH the folder that gives it
//! rubocop (`cctao_path_for`) then the system folders; rubocop's launcher names its ruby by absolute path. Only when
//! rubocop is not on the PATH `cctao` gets (`on_cctao_path`, which runs nothing) is the reported case NOT RUN, with
//! `cctao`'s reason, never PASS; `cctao` must then report the rule not available.

use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::check::Check;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version::probed_version;
use crate::repo::Repo;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::engine_fields::engine_fields;
use crate::engine_free_path::engine_free_path;
use crate::temp_home::TempHome;

const RULE: &str = "rb-useless-assignment";
const FIX: &str = "Remove the assignment or use the variable.";

const RULES: &str = r#"version = 1

[[rule]]
id = "rb-useless-assignment"
engine = "rubocop"
check = "Lint/UselessAssignment"
severity = "error"
fix = "Remove the assignment or use the variable."
"#;

// Line 4 of EXAMPLE assigns `unused`, never read; CLEAN assigns nothing.
const EXAMPLE: &str = "# frozen_string_literal: true\n\ndef sample\n  unused = 1\n  nil\nend\n";
const CLEAN: &str = "# frozen_string_literal: true\n\ndef other\n  nil\nend\n";

/// A repository holding the rule file, example.rb and clean.rb, committed.
fn ruby_repo() -> Repo {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("example.rb", EXAMPLE);
    repo.write("clean.rb", CLEAN);
    repo.commit("ruby files");
    repo
}

#[test]
fn a_rubocop_offense_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_rubocop_offense_is_reported_with_its_rule_place_fix_and_version",
        "rule rb-useless-assignment (rubocop, Lint/UselessAssignment), no .rubocop.yml; example.rb line 4 is \
         `unused = 1`, never read; clean.rb assigns nothing; PATH is rubocop's folder then the system folders \
         (`cctao_path_for`)",
    );
    let repo = ruby_repo();
    let args = ["check", "--json"];
    let path = cctao_path_for(&["rubocop"]);
    let a = cctao_with_path(&repo, &args, Some(&path));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["rubocop"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a quality error is the refusal (S-15): {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "one finding, in example.rb; clean.rb passes: {:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "rubocop");
    assert_eq!(f[0]["path"], "example.rb");
    assert_eq!(f[0]["line"], 4);
    assert_eq!(f[0]["fix"], FIX);
    let version = probed_version("rubocop", &["--force-default-config", "--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "rubocop", "version": version }]), "{:#}", a.json);
}

#[test]
fn rubocop_off_path_is_not_available() {
    let mut check = Check::new(
        "rubocop_off_path_is_not_available",
        "rule rb-useless-assignment (rubocop, Lint/UselessAssignment) over the same files; cctao runs with PATH a \
         folder holding git alone (`engine_free_path`), which holds no rubocop",
    );
    let repo = ruby_repo();
    let args = ["check", "--json"];
    let bin = TempHome::new();
    let a = cctao_with_path(&repo, &args, Some(&engine_free_path(bin.path())));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "rubocop".to_string())], "{:#}", a.json);
}
