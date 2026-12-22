// codechi:test rit
//! Done 9 (detekt) (SPEC-engines-common Done 9): a rule naming the engine reports a known violation, in a file the
//! test made, with its rule, its place and its fix text, and the report lists the engine's version; with the engine
//! off the PATH, the same rule reports "not available" (exit 3). One rule, `engine = "detekt"`, `check =
//! "MagicNumber"`; src/Demo.kt multiplies by 3.14159 on line 4, src/Clean.kt holds a named constant. cctao runs with
//! PATH the folders that give it detekt and java (`cctao_path_for`) then the system folders, and with the parent's
//! JAVA_HOME when it has one, so detekt's launcher finds a Java on every OS (Homebrew's script uses that JAVA_HOME over
//! its own default); with no java found either way the case is NOT RUN with that reason. detekt starts a JVM, so
//! nothing here is timed. When detekt is not on the PATH `cctao` gets (`on_cctao_path`, which runs nothing), the
//! reported case is NOT RUN, with `cctao`'s reason, never PASS; `cctao` must then report the rule not available.

use serde_json::json;

use crate::absent_engine_reason::absent_engine_reason;
use crate::check::Check;
use crate::not_available_pairs::not_available_pairs;
use crate::on_cctao_path::on_cctao_path;
use crate::probed_version_with::probed_version_with;
use crate::cctao_with_env::cctao_with_env;
use crate::repo::Repo;
use crate::cctao::cctao_with_path;
use crate::cctao_path_for::cctao_path_for;
use crate::engine_fields::engine_fields;
use crate::engine_free_path::engine_free_path;
use crate::temp_home::TempHome;

const RULE: &str = "kt-magic-number";
const FIX: &str = "Replace the magic number with a named constant.";

const RULES: &str = r#"version = 1

[[rule]]
id = "kt-magic-number"
engine = "detekt"
check = "MagicNumber"
severity = "error"
fix = "Replace the magic number with a named constant."
"#;

// Line 4 of DEMO holds the magic number 3.14159; CLEAN names its only number.
const DEMO: &str = "package demo\n\nfun area(r: Double): Double {\n    return r * r * 3.14159\n}\n";
const CLEAN: &str = "package demo\n\nconst val ONE = 1\n";

/// A repository holding the rule file, src/Demo.kt and src/Clean.kt, committed.
fn kotlin_repo() -> Repo {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("src/Demo.kt", DEMO);
    repo.write("src/Clean.kt", CLEAN);
    repo.commit("kotlin files");
    repo
}

fn absent_java_reason(vars: &[(String, String)]) -> Option<String> {
    if on_cctao_path("java") {
        return None;
    }
    if let Some((_, home)) = vars.iter().find(|(name, _)| name == "JAVA_HOME") {
        let java = std::path::Path::new(home).join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
        if on_cctao_path(&java.to_string_lossy()) {
            return None;
        }
    }
    Some("no java: not on the PATH cctao gets, and JAVA_HOME does not name one".to_string())
}

#[test]
fn a_detekt_finding_is_reported_with_its_rule_place_fix_and_version() {
    let mut check = Check::new(
        "a_detekt_finding_is_reported_with_its_rule_place_fix_and_version",
        "rule kt-magic-number (detekt, MagicNumber); src/Demo.kt line 4 multiplies by 3.14159, src/Clean.kt holds a \
         named constant; PATH is detekt's and java's folders then the system folders, with JAVA_HOME when set",
    );
    let repo = kotlin_repo();
    let args = ["check", "--json"];
    let path = cctao_path_for(&["detekt", "java"]);
    let vars: Vec<(String, String)> = std::env::var("JAVA_HOME")
        .ok()
        .filter(|v| !v.is_empty())
        .map(|v| ("JAVA_HOME".to_string(), v))
        .into_iter()
        .collect();
    let a = cctao_with_env(&repo, &args, Some(&path), &vars);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["detekt"], RULE) {
        check.not_run(why);
        return;
    }
    if let Some(why) = absent_java_reason(&vars) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a quality error is the refusal (S-15): {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "one finding, in src/Demo.kt; src/Clean.kt passes: {:#}", a.json);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "detekt");
    assert_eq!(f[0]["path"], "src/Demo.kt");
    assert_eq!(f[0]["line"], 4);
    assert_eq!(f[0]["fix"], FIX);
    let version = probed_version_with("detekt", &["--version"], repo.path(), Some(&path), &vars);
    assert_eq!(engine_fields(&a.json), json!([{ "engine": "detekt", "version": version }]), "{:#}", a.json);
}

#[test]
fn detekt_off_path_is_not_available() {
    let mut check = Check::new(
        "detekt_off_path_is_not_available",
        "rule kt-magic-number (detekt, MagicNumber) over the same files; cctao runs with PATH a folder holding git \
         alone (`engine_free_path`), which holds no detekt",
    );
    let repo = kotlin_repo();
    let args = ["check", "--json"];
    let bin = TempHome::new();
    let a = cctao_with_path(&repo, &args, Some(&engine_free_path(bin.path())));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    assert_eq!(not_available_pairs(&a), vec![(RULE.to_string(), "detekt".to_string())], "{:#}", a.json);
}
