// codechi:test rit
//! Done 4: an absent engine. "A rule whose linter is not installed, and a rule that needs Tessera with no Tessera, each
//! report 'not available'." Not available is never clean (mission 5): its own exit code, 3 (S-15).

use rules::Engine;

use crate::check::Check;
use crate::cctao_env::cctao_env;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;
use crate::cctao::cctao_with_path;
use crate::engine_free_path::engine_free_path;

const RULES: &str = r#"version = 1

[[rule]]
id = "tessera-erosion"
engine = "tessera"
check = "erosion"
severity = "warning"
fix = "Split the file along its seams."

[[rule]]
id = "ting-erosion"
engine = "ting"
check = "erosion"
severity = "warning"
fix = "Split the file along its seams."

[[rule]]
id = "swift-force-cast"
engine = "swiftlint"
check = "force_cast"
severity = "error"
fix = "Use `as?` and handle nil."
"#;

#[test]
fn an_absent_linter_and_absent_tessera_each_report_not_available() {
    let mut check = Check::new(
        "an_absent_linter_and_absent_tessera_each_report_not_available",
        &format!(
            "rules tessera-erosion ({}), ting-erosion (ting), then swift-force-cast (swiftlint); cctao runs with PATH \
             a folder holding git alone (`engine_free_path`), which holds neither swiftlint nor ts",
            Engine::Tessera.name()
        ),
    );
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("Sources/App.swift", "let x = y as! Int\n");
    repo.commit("a swift file");
    let args = ["check", "--json"];
    let bin = TempHome::new();
    let path = engine_free_path(bin.path());
    let a = cctao_with_path(&repo, &args, Some(&path));
    check.saw_cctao(&args, a.code, &a.json);
    assert_eq!(a.code, 3, "not available has its own code: {:#}\n{}", a.json, a.stderr);
    assert!(a.findings().is_empty(), "nothing is reported as found: {:#}", a.json);
    let mut missing: Vec<(String, String)> = a.json["not_available"]
        .as_array()
        .unwrap_or_else(|| panic!("no not_available list: {:#}", a.json))
        .iter()
        .map(|n| (n["rule"].as_str().unwrap_or("").into(), n["engine"].as_str().unwrap_or("").into()))
        .collect();
    missing.sort();
    assert_eq!(
        missing,
        vec![
            (String::from("swift-force-cast"), String::from("swiftlint")),
            (String::from("tessera-erosion"), Engine::Tessera.name().into()),
            (String::from("ting-erosion"), Engine::Tessera.name().into()),
        ],
        "all three rules, each with its engine: {:#}",
        a.json
    );
    // `cctao_with_path` keeps only the parsed JSON, so the printed bytes come from a second run in the same environment.
    let home = TempHome::new();
    let out = run_clean(env!("CARGO_BIN_EXE_cctao"), &args, repo.path(), cctao_env(Some(&path), home.path()));
    let printed = String::from_utf8(out.stdout).unwrap();
    // `engines` lists only an engine cctao found, so neither absent swiftlint nor Ting is in it.
    assert!(printed.contains(r#""engines":[]"#), "no engine was found, so none is listed: {printed}");
    let value: serde_json::Value = serde_json::from_str(&printed).unwrap_or_else(|e| panic!("stdout is not JSON ({e}): {printed}"));
    assert_eq!(value["engines"], serde_json::json!([]), "{printed}");
}
