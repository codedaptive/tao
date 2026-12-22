// codechi:test rit

use crate::cctao::cctao;
use crate::cctao_env::cctao_env;
use crate::check::Check;
use crate::on_cctao_path::on_cctao_path;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;

const RULES: &str = r#"version = 1

[[rule]]
id = "use-lib"
engine = "ruff"
check = "F401"
fix = "Remove the import."
library = "HouseLog"
sample = "src/good.py"

[[rule]]
id = "plain"
engine = "ruff"
check = "E711"
fix = "Compare with is None."
"#;

const PYTHON: &str = "import os\n\n\ndef f(x):\n    return x == None\n";

fn ruff_repo(check: &mut Check) -> Option<Repo> {
    if !on_cctao_path("ruff") {
        check.not_run("ruff is not on cctao's PATH");
        return None;
    }
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("app.py", PYTHON);
    repo.commit("ruff findings");
    Some(repo)
}

#[test]
fn a_rule_with_library_and_sample_carries_both_in_its_json_finding() {
    let mut check = Check::new(
        "a_rule_with_library_and_sample_carries_both_in_its_json_finding",
        "app.py: use-lib (F401, line 1) names HouseLog and src/good.py; plain (E711, line 5) names neither",
    );
    let Some(repo) = ruff_repo(&mut check) else { return };
    let args = ["check", "--json"];
    let answer = cctao(&repo, &args);
    check.saw_cctao(&args, answer.code, &answer.json);
    assert_eq!(answer.code, 1, "the two ruff rules refuse: {:#}\n{}", answer.json, answer.stderr);
    let findings = answer.findings();
    assert_eq!(findings.len(), 2, "exactly two findings: {:#}", answer.json);
    let use_lib = findings.iter().find(|f| f["rule"] == "use-lib").expect("use-lib finding");
    assert_eq!(use_lib["library"], "HouseLog");
    assert_eq!(use_lib["sample"], "src/good.py");
    let plain = findings.iter().find(|f| f["rule"] == "plain").expect("plain finding");
    assert!(plain.get("library").is_some());
    assert!(plain.get("sample").is_some());
    assert!(plain["library"].is_null());
    assert!(plain["sample"].is_null());
}

#[test]
fn a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix() {
    let mut check = Check::new(
        "a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix",
        "two ruff findings in text; use-lib prints use and see, plain ends after its fix",
    );
    let Some(repo) = ruff_repo(&mut check) else { return };
    let home = TempHome::new();
    let output = run_clean(env!("CARGO_BIN_EXE_cctao"), &["check"], repo.path(), cctao_env(None, home.path()));
    let stdout = String::from_utf8(output.stdout).unwrap();
    check.saw.extend(stdout.lines().map(str::to_string));
    let lines: Vec<&str> = stdout.lines().collect();
    let use_fix = lines.iter().position(|line| *line == "  fix: Remove the import.").expect("use-lib fix line");
    assert_eq!(lines.get(use_fix + 1), Some(&"  use: HouseLog; see src/good.py"));
    let plain_fix = lines.iter().position(|line| *line == "  fix: Compare with is None.").expect("plain fix line");
    assert_eq!(lines.get(plain_fix + 1), Some(&""));
}
