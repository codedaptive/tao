// codechi:test rit
//! Done 9 (swift-package) (SPEC-engines-common Done 9, SPEC-scripted-checks WO-engines-layers): a rule naming the
//! engine reports a known violation, in packages the test made, with its rule, its place and its fix text, and the
//! report lists the engine's version; with swift off the PATH, the same rule reports "not available" (exit 3). One
//! rule, `engine = "swift-package"`, `check = "layers"`, with `layers = ["libs", "apps"]`, lowest first. The
//! repository holds two packages, libs/Low and apps/High; Low depends on High by path, so the lower layer depends on
//! the higher one: one finding on libs/Low/Package.swift, with no line (the tool's answer gives none, and `--json`
//! writes it as null). The reported case runs on macOS, Linux and Windows with what a Swift install gives a user
//! (`SwiftInstall`): PATH is swift's folder then the system folders (`cctao_path_for`), swift being /usr/bin/swift on
//! macOS (not a PATH shim) and the swift on the PATH on Linux and Windows; on Windows PATH also holds Swift's runtime
//! folders, after the toolchain's, and `cctao` gets SDKROOT; the version probe runs with the same PATH and SDKROOT.
//! When that install is not found on Linux or Windows, the case fails naming what is missing. When /usr/bin/swift is
//! absent on macOS (`on_cctao_path`, which runs nothing), the reported case is NOT RUN with `cctao`'s reason, never
//! PASS.
//! The off-PATH case runs everywhere with PATH a folder holding no swift, and names the rule file with
//! `--rules`, since without it cctao finds the rule file through git, a usage error with no git (exit 2).

use serde_json::{json, Value};

use crate::absent_engine_reason::absent_engine_reason;
use crate::check::Check;
use crate::not_available_pairs::not_available_pairs;
use crate::probed_version_with::probed_version_with;
use crate::repo::Repo;
use crate::temp_home::TempHome;
use crate::cctao::cctao_with_path;
use crate::cctao_with_env::cctao_with_env;
use crate::engine_fields::engine_fields;
use crate::swift_install::SwiftInstall;

const RULE: &str = "layers-swift";
const FIX: &str = "Depend only on packages in your own layer or below.";

const RULES: &str = r#"version = 1

[[rule]]
id = "layers-swift"
engine = "swift-package"
check = "layers"
severity = "error"
fix = "Depend only on packages in your own layer or below."
params = { layers = ["libs", "apps"] }
"#;

/// A committed repository holding the rule file and two packages, libs/Low depending by path on apps/High.
fn layers_repo() -> Repo {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write(".gitignore", ".build/\n");
    repo.write(
        "libs/Low/Package.swift",
        "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Low\",\n    \
         dependencies: [.package(path: \"../../apps/High\")],\n    targets: [.target(name: \"Low\")]\n)\n",
    );
    repo.write("libs/Low/Sources/Low/Low.swift", "public func low() {}\n");
    repo.write(
        "apps/High/Package.swift",
        "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"High\",\n    \
         products: [.library(name: \"High\", targets: [\"High\"])],\n    targets: [.target(name: \"High\")]\n)\n",
    );
    repo.write("apps/High/Sources/High/High.swift", "public func high() {}\n");
    repo.commit("a lower package depending on a higher one");
    repo
}

#[test]
fn a_swift_package_layer_breach_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_swift_package_layer_breach_is_reported_with_its_rule_place_fix_and_version",
        "rule layers-swift (swift-package, layers, layers [libs, apps]); libs/Low depends by path on apps/High; PATH \
         is swift's folder (then, on Windows, Swift's runtime folders, with SDKROOT set) then the system folders",
    );
    let install =
        SwiftInstall::find().unwrap_or_else(|missing| panic!("Swift is not installed as a user has it: {missing}"));
    let repo = layers_repo();
    let args = ["check", "--json"];
    let a = cctao_with_env(&repo, &args, Some(&install.path), &install.vars);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &[&install.swift], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a quality error is the refusal (S-15): {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "one finding, on the lower package's manifest: {:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "swift-package");
    assert_eq!(f[0]["path"], "libs/Low/Package.swift");
    assert_eq!(f[0].get("line"), Some(&Value::Null), "a finding with no line has line null: {:#}", a.json);
    assert_eq!(f[0]["what"], "libs/Low (layer libs) depends on apps/High (layer apps), a higher layer");
    assert_eq!(f[0]["fix"], FIX);
    let version = probed_version_with(&install.swift, &["--version"], repo.path(), Some(&install.path), &install.vars);
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "swift-package", "version": version }]), "{:#}", a.json);
}

#[test]
fn swift_package_off_path_is_not_available() {
    let mut check = Check::new(
        "swift_package_off_path_is_not_available",
        "rule layers-swift (swift-package, layers) over the same packages; `--rules <the rule file>`; cctao runs with \
         PATH a folder the test made, which holds no swift",
    );
    let repo = layers_repo();
    let no_swift = TempHome::new();
    let rules = repo.path().join("tao.toml").display().to_string();
    let args = ["check", "--rules", rules.as_str(), "--json"];
    let a = cctao_with_path(&repo, &args, Some(&no_swift.path().display().to_string()));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "swift-package".to_string())], "{:#}", a.json);
}
