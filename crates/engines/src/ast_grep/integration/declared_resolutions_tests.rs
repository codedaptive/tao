// codechi:test zit
use crate::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RuleFile, RuleOutcome};
use std::fs;
use std::path::PathBuf;

#[path = "../../../tests/support/git.rs"]
mod git_support;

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

const RULE: &str = r#"version = 1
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

struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-declared-resolutions-{tag}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let repo = Self(fs::canonicalize(path).unwrap());
        git_support::git(&repo.0, &["init", "-q"], b"");
        for (path, text) in [
            ("tao.toml", RULE),
            ("ast-grep/python-module-functions.yml", PYTHON_MODULE_FUNCTIONS),
            ("ccting.json", r#"{"resolve": [{"language": "python", "call": "host.<name>", "to": ["bin/land_v55/**/<name>.py", "share/<name>.py"]}]}"#),
            ("bin/land_v55/steps/die.py", "def die():\n    pass\n"),
            ("share/die.py", "def die():\n    pass\n"),
            ("share/land.py", "def land():\n    pass\n\ndef _helper():\n    pass\n"),
            ("share/hold.py", "@decorator\nasync def hold():\n    def nested():\n        pass\n\nclass Thing:\n    def method(self):\n        pass\n"),
            ("bin/land_v55/deep/sub/push.py", "def push():\n    pass\n"),
            ("bin/land_v55/.hidden/send.py", "def send():\n    pass\n"),
            (".gitignore", "bin/land_v55/ignored/\n"),
            ("bin/land_v55/ignored/keep.py", "def keep():\n    pass\n"),
        ] {
            let full = repo.0.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
        }
        git_support::git(&repo.0, &["add", "."], b"");
        git_support::git(&repo.0, &["add", "-f", "bin/land_v55/ignored/keep.py"], b"");
        git_support::git(&repo.0, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base"], b"");
        repo
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn declared_resolutions_report_duplicate_names_and_extra_module_functions() {
    let repo = Repo::new("dan");
    assert_eq!(availability_in(Engine::AstGrep, &repo.0), Availability::Available);
    let file = RuleFile::read(&repo.0.join("tao.toml")).unwrap();
    let runs = run_rules_versioned_at(&file, &repo.0, &[], None).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
        panic!("expected findings, got {:?}", runs[0].outcome);
    };
    for finding in findings {
        assert_eq!(finding.fix, "Give each declared file one module-level function named as the file, and one file per name; or change the resolve entry in ccting.json.");
        if finding.path.as_str().ends_with("die.py") {
            assert_eq!(finding.col, None);
        }
    }
    let mut actual: Vec<_> = findings.iter().map(|finding| (finding.path.as_str(), finding.line, finding.what.as_str())).collect();
    actual.sort();
    assert_eq!(actual, vec![
        ("bin/land_v55/steps/die.py", None, "resolve entry 1 (host.<name>) declares die in 2 files (share/die.py); Ting binds none of them"),
        ("share/die.py", None, "resolve entry 1 (host.<name>) declares die in 2 files (bin/land_v55/steps/die.py); Ting binds none of them"),
        ("share/land.py", Some(1), "resolve entry 1 (host.<name>) declares land here, but the file defines land, _helper"),
    ]);
}
