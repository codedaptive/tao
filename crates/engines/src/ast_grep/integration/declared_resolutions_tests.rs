// codechi:test zit
use crate::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RuleFile, RuleOutcome, RuleSetting};
use std::fs;
use std::path::PathBuf;

#[path = "../../../tests/support/git.rs"]
mod git_support;
#[path = "../../../tests/support/read_rule_file.rs"]
mod read_rule_file;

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
            ("bin/land_v55/.hidden/send.py", "def send():\n    pass\n\ndef extra():\n    pass\n"),
            (".gitignore", "bin/land_v55/ignored/\n"),
            ("bin/land_v55/ignored/keep.py", "def keep():\n    pass\n\ndef extra():\n    pass\n"),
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
    assert_eq!(availability_in(Engine::AstGrep, &repo.0, crate::disk_ports::disk_ports()), Availability::Available);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let runs = run_rules_versioned_at(&file, &repo.0, &[], None, crate::disk_ports::disk_ports()).runs;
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
        ("bin/land_v55/ignored/keep.py", Some(1), "resolve entry 1 (host.<name>) declares keep here, but the file defines keep, extra"),
        ("bin/land_v55/steps/die.py", None, "resolve entry 1 (host.<name>) declares die in 2 files (share/die.py); Ting binds none of them"),
        ("share/die.py", None, "resolve entry 1 (host.<name>) declares die in 2 files (bin/land_v55/steps/die.py); Ting binds none of them"),
        ("share/land.py", Some(1), "resolve entry 1 (host.<name>) declares land here, but the file defines land, _helper"),
    ]);
}

fn resolve(
    repo: &Repo,
    scope: &str,
    run: &dyn Fn(&procio::Cmd) -> Result<procio::Output, procio::ProcError>,
) -> Result<Vec<crate::Hit>, crate::types::Stop> {
    use super::super::{resolve_ast_grep, AST_GREP};
    let file = RuleFile::parse(&RULE.replace("**/*.py", scope), &repo.0).unwrap();
    let host = crate::host::Host {
        ports: crate::disk_ports::disk_ports(),
        run, on_path: &|_| panic!("unexpected lookup"), raw_chars: &Default::default(),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    resolve_ast_grep(&AST_GREP, &file.rules[0], &repo.0, &host, PYTHON_MODULE_FUNCTIONS, "ccting.json")
}

#[test]
fn resolve_checks_the_config_and_file_list_before_scanning() {
    use crate::types::Stop;
    let repo = Repo::new("config");
    let config = repo.0.join("ccting.json");
    let never = |_: &procio::Cmd| panic!("no scan expected");
    assert_eq!(resolve(&repo, "other/*.py", &never), Ok(vec![]));
    fs::remove_file(&config).unwrap();
    assert_eq!(resolve(&repo, "**/*.py", &never), Err(Stop::NoFiles {
        why: "ccting.json declares no resolve entries".into(),
    }));
    fs::create_dir(&config).unwrap();
    assert_eq!(resolve(&repo, "**/*.py", &never), Err(Stop::Failed {
        code: None, stderr: "cannot read resolve config ccting.json: ast-grep rule ccting.json is not a regular file".into(),
    }));
    fs::remove_dir(&config).unwrap();
    fs::write(&config, r#"{"resolve":false}"#).unwrap();
    assert_eq!(resolve(&repo, "**/*.py", &never), Err(Stop::Failed {
        code: None, stderr: "resolve config ccting.json: resolve is not a list".into(),
    }));
    fs::write(&config, r#"{"resolve":[{"language":"rust"}]}"#).unwrap();
    assert_eq!(resolve(&repo, "**/*.py", &never), Ok(vec![crate::Hit {
        path: rules::RelPath::new("ccting.json"), line: None, col: None,
        what: "resolve entry 1: language rust is not python; Ting skips it".into(),
    }]));
    fs::write(repo.0.join(".git/index"), "broken").unwrap();
    assert_eq!(resolve(&repo, "**/*.py", &never), Err(Stop::Failed {
        code: Some(128), stderr: "fatal: .git/index: index file smaller than expected".into(),
    }));
}

#[test]
fn a_resolve_config_through_a_linked_folder_is_refused() {
    use super::super::{resolve_ast_grep, AST_GREP};
    use crate::types::Stop;

    let repo = Repo::new("linked-config");
    fs::create_dir(repo.0.join("real")).unwrap();
    fs::copy(repo.0.join("ccting.json"), repo.0.join("real/ccting.json")).unwrap();
    ports::Files::make_link(&host::Disk, &repo.0.join("real"), &repo.0.join("sub")).unwrap();
    let file = RuleFile::parse(RULE, &repo.0).unwrap();
    let host = crate::host::Host {
        ports: crate::disk_ports::disk_ports(),
        run: &|_| panic!("no scan expected"), on_path: &|_| panic!("unexpected lookup"),
        raw_chars: &Default::default(), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    assert_eq!(
        resolve_ast_grep(&AST_GREP, &file.rules[0], &repo.0, &host, PYTHON_MODULE_FUNCTIONS, "sub/ccting.json"),
        Err(Stop::Failed {
            code: None,
            stderr: "cannot read resolve config sub/ccting.json: ast-grep rule sub/ccting.json meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into(),
        })
    );
    fs::write(repo.0.join("real/ccting.json"), r#"{"resolve":[{"language":"rust"}]}"#).unwrap();
    let through = crate::host::Host { settings: &[RuleSetting::AstGrepRuleThroughLinks], ..host };
    assert_eq!(
        resolve_ast_grep(&AST_GREP, &file.rules[0], &repo.0, &through, PYTHON_MODULE_FUNCTIONS, "sub/ccting.json"),
        Ok(vec![crate::Hit {
            path: rules::RelPath::new("sub/ccting.json"), line: None, col: None,
            what: "resolve entry 1: language rust is not python; Ting skips it".into(),
        }])
    );
}

#[test]
fn resolve_scans_only_scoped_declarations_and_propagates_scan_errors() {
    use crate::types::Stop;
    let repo = Repo::new("scans");
    fs::write(repo.0.join("share/hold-more.py"), "").unwrap();
    let missing = |cmd: &procio::Cmd| {
        assert_eq!(cmd.args[7..], ["--json=stream", "./share/hold.py"]);
        Err(procio::ProcError::NotFound { program: "ast-grep".into() })
    };
    assert_eq!(resolve(&repo, "share/hold*.py", &missing), Err(Stop::NotOnPath { program: "ast-grep".into() }));
    let malformed = |_: &procio::Cmd| Ok(procio::Output {
        code: Some(0), stdout: b"not-json".to_vec(), stderr: vec![],
    });
    assert_eq!(resolve(&repo, "share/hold*.py", &malformed), Err(Stop::Failed {
        code: Some(0), stderr: "ast-grep output is not JSON match lines (exit Some(0)): not-json".into(),
    }));
}
