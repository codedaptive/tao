// codechi:test rit
//! Done 9 (cargo-metadata) (SPEC-engines-common Done 9, SPEC-scripted-checks WO-engines-layers): a rule naming the
//! engine reports a known violation, in packages the test made, with its rule, its place and its fix text, and the
//! report lists the engine's version; with cargo off the PATH, the same rule reports "not available" (exit 3). One
//! rule, `engine = "cargo-metadata"`, `check = "layers"`, with `layers = ["libs", "apps"]`, lowest first. The
//! repository is a virtual workspace whose members are libs/low and apps/high; low depends on high by path, so the
//! lower layer depends on the higher one: one finding on libs/low/Cargo.toml, with no line (the tool's answer gives
//! none, and `--json` writes it as null). Path dependencies only, since engines runs `cargo metadata --offline`. The
//! reported case runs `cctao check` with PATH the folder that gives it cargo (`cctao_path_for`) then the system
//! folders, so cctao runs the cargo `probed_version` reads. The off-PATH case gives the engine-free PATH
//! (`engine_free_path`), which holds git but no cargo, so cctao still finds the rule file through git. Only when cargo
//! is not on the PATH `cctao` gets (`on_cctao_path`, which runs nothing) is the reported case NOT RUN, with `cctao`'s
//! reason, never PASS.

use serde_json::{json, Value};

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

const RULE: &str = "layers-rust";
const FIX: &str = "Depend only on packages in your own layer or below.";

const RULES: &str = r#"version = 1

[[rule]]
id = "layers-rust"
engine = "cargo-metadata"
check = "layers"
severity = "error"
fix = "Depend only on packages in your own layer or below."
params = { layers = ["libs", "apps"] }
"#;

/// A committed repository holding the rule file and a virtual workspace in which libs/low depends by path on
/// apps/high.
fn layers_repo() -> Repo {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write(".gitignore", "target/\n");
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"libs/low\", \"apps/high\"]\nresolver = \"2\"\n");
    repo.write(
        "libs/low/Cargo.toml",
        "[package]\nname = \"low\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\nhigh = { path = \"../../apps/high\" }\n",
    );
    repo.write("libs/low/src/lib.rs", "pub fn low() {}\n");
    repo.write("apps/high/Cargo.toml", "[package]\nname = \"high\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("apps/high/src/lib.rs", "pub fn high() {}\n");
    repo.commit("a lower package depending on a higher one");
    repo
}

#[test]
fn a_cargo_metadata_layer_breach_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_cargo_metadata_layer_breach_is_reported_with_its_rule_place_fix_and_version",
        "rule layers-rust (cargo-metadata, layers, layers [libs, apps]); a virtual workspace whose libs/low depends by \
         path on apps/high; PATH is cargo's folder then the system folders (`cctao_path_for`)",
    );
    let repo = layers_repo();
    let args = ["check", "--json"];
    let a = cctao_with_path(&repo, &args, Some(&cctao_path_for(&["cargo"])));
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["cargo"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a quality error is the refusal (S-15): {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "one finding, on the lower package's manifest: {:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "cargo-metadata");
    assert_eq!(f[0]["path"], "libs/low/Cargo.toml");
    assert_eq!(f[0].get("line"), Some(&Value::Null), "a finding with no line has line null: {:#}", a.json);
    assert_eq!(f[0]["what"], "libs/low (layer libs) depends on apps/high (layer apps), a higher layer");
    assert_eq!(f[0]["fix"], FIX);
    let version = probed_version("cargo", &["--version"], repo.path());
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "cargo-metadata", "version": version }]), "{:#}", a.json);
}

#[test]
fn cargo_metadata_off_path_is_not_available() {
    let mut check = Check::new(
        "cargo_metadata_off_path_is_not_available",
        "rule layers-rust (cargo-metadata, layers) over the same workspace; cctao runs with PATH a folder holding git \
         alone (`engine_free_path`), which holds no cargo",
    );
    let repo = layers_repo();
    let args = ["check", "--json"];
    let bin = TempHome::new();
    let a = cctao_with_path(&repo, &args, Some(&engine_free_path(bin.path())));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "cargo-metadata".to_string())], "{:#}", a.json);
}
