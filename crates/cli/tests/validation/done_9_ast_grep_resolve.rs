// codechi:test rit
use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao;
use crate::check::Check;
use crate::repo::Repo;

const RULE: &str = "ting-declared-resolutions-hold";
const FIX: &str = "Give each declared file one module-level function named as the file, and one file per name; or change the resolve entry in ccting.json.";

const PYTHON_MODULE_FUNCTIONS: &str = r#"id: python-module-functions
language: Python
message: module-level function
rule:
  kind: function_definition
  has:
    field: name
    pattern: $NAME
  any:
    - inside:
        kind: module
    - inside:
        kind: decorated_definition
        inside:
          kind: module
"#;

const RULES: &str = r#"version = 1
[[rule]]
id = "ting-declared-resolutions-hold"
engine = "ast-grep"
kind = "quality"
check = "ast-grep/python-module-functions.yml"
paths = ["**/*.py"]
severity = "error"
fix = "Give each declared file one module-level function named as the file, and one file per name; or change the resolve entry in ccting.json."
params = { resolve = "ccting.json" }
"#;

#[test]
fn a_declared_resolution_that_does_not_hold_is_reported_with_its_rule_place_and_fix() {
    let mut check = Check::new(
        "a_declared_resolution_that_does_not_hold_is_reported_with_its_rule_place_and_fix",
        "ccting.json maps host.<name> to share/<name>.py; land.py defines only land, but push.py defines push and _helper",
    );
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    repo.write("ast-grep/python-module-functions.yml", PYTHON_MODULE_FUNCTIONS);
    repo.write(
        "ccting.json",
        r#"{"resolve":[{"language":"python","call":"host.<name>","to":["share/<name>.py"]}]}"#,
    );
    repo.write("share/land.py", "def land():\n    pass\n");
    repo.write("share/push.py", "def push():\n    pass\n\ndef _helper():\n    pass\n");
    repo.commit("declare land and push with an extra helper in push.py");

    let args = ["check", "--json"];
    let a = cctao(&repo, &args);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["ast-grep"], RULE) {
        check.not_run(why);
        return;
    }
    assert_eq!(a.code, 1, "a broken declaration is a quality error: {:#}\n{}", a.json, a.stderr);
    let f = a.findings();
    assert_eq!(f.len(), 1, "only push.py breaks the rule: {:#}\n{}", a.json, a.stderr);
    assert_eq!(f[0]["rule"], RULE);
    assert_eq!(f[0]["engine"], "ast-grep");
    assert_eq!(f[0]["path"], "share/push.py");
    assert_eq!(f[0]["line"], 1);
    assert_eq!(f[0]["fix"], FIX);
    assert_eq!(
        f[0]["what"],
        "resolve entry 1 (host.<name>) declares push here, but the file defines push, _helper"
    );
}
