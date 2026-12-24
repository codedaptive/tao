// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::super::BaselineWorld;
use super::home::Home;
use std::fs;
use crate::app::run_rules;
use crate::app::RulesWorld;
use crate::RulesArgs;
use engines::Availability;
use ports::{CommitDetails, Person, RepoError};
use report::Oid;
use rules::{Engine, Problem, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn loosened_needs_a_rule_file_before_it_reads_the_base() {
    let repo = Home((BaselineWorld::real(real_ports(), real_report_ports()).make_folder)().unwrap());
    let world = super::super::RulesWorld::real(real_ports(), real_clock());
    let path = program_path::strip_verbatim_disk(&repo.0.canonicalize().unwrap()).join("tao.toml");
    assert_eq!((world.now_bytes)(&path), None);
    let args = crate::RulesArgs { base: Some("HEAD".into()), loosened: true, ..Default::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(crate::run_rules(&args, &repo.0, &world, &mut out, &mut err), 2);
    assert!(out.is_empty());
    assert_eq!(String::from_utf8(err).unwrap().lines().next(), Some(format!("cctao: no rule file at {}", path.display()).as_str()));
    fs::write(&path, [255]).unwrap();
    assert_eq!((world.now_bytes)(&path), Some(vec![255]));
}

const OID: &str = "0123456789abcdef0123456789abcdef01234567";

const ONE_RULE: &str = r#"version = 1
[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
"#;

const AST_RULE: &str = r#"version = 1
[[rule]]
id = "shape"
engine = "ast-grep"
check = "../outside.yml"
fix = "fix"
"#;

#[derive(Clone, Copy)]
enum Base {
    NoCommit,
    RevGitError,
    BlobGitError,
    NoFile,
    NotUtf8,
    Text(&'static str),
}

fn git_error() -> RepoError {
    RepoError::Failed { message: "fatal: boom".into(), exit_status: Some(128) }
}

const HEAD: &str = "c0ffee0123456789abcdef0123456789abcdef01";

fn details() -> CommitDetails {
    let person = Person { name: "Ana".into(), email: "ana@example.com".into(), date: "0 +0000".into() };
    CommitDetails {
        tree: ports::Oid("4b825dc642cb6eb9a060e54bf8d69288fbee4904".into()),
        parents: vec![ports::Oid(OID.into())],
        author: person.clone(),
        committer: person,
        message: "loosen\n".into(),
    }
}

fn loosened(base: Base, now: Option<&'static str>, history: bool) -> (u8, String, String) {
    loosened_with(base, now, history, [None, None], false)
}

fn loosened_with(
    base: Base,
    now: Option<&'static str>,
    history: bool,
    [ruff_base, ruff_now]: [Option<&'static str>; 2],
    json: bool,
) -> (u8, String, String) {
    let toplevel = |cwd: &Path| -> Result<PathBuf, RepoError> {
        assert!(cwd == Path::new("/repo/src") || cwd == Path::new("/repo"), "toplevel asked in {}", cwd.display());
        Ok(PathBuf::from("/repo"))
    };
    let read = |path: &Path| -> Result<RuleFile, Vec<Problem>> {
        assert_eq!(path, Path::new("/repo/tao.toml"));
        match now {
            Some(text) => Ok(RuleFile::parse(text, Path::new("/repo")).unwrap()),
            None => Err(vec![Problem { line: 2, col: 1, what: "unknown key".into(), fix: "Remove the key.".into() }]),
        }
    };
    let rev_parse = |folder: &Path, rev: &str| -> Result<Option<Oid>, RepoError> {
        assert_eq!(folder, Path::new("/repo"));
        match (rev, base) {
            ("HEAD", _) => Ok(Oid::parse(HEAD)),
            ("v1", Base::NoCommit) => Ok(None),
            ("v1", Base::RevGitError) => Err(git_error()),
            ("v1", _) => Ok(Oid::parse(OID)),
            _ => panic!("rev_parse asked for {rev}"),
        }
    };
    let blob_at = |folder: &Path, oid: &Oid, path: &str| -> Result<Option<Vec<u8>>, RepoError> {
        assert_eq!(folder, Path::new("/repo"));
        if path == "../outside.yml" {
            assert_eq!(oid.as_str(), OID);
            return Err(git_error());
        }
        if path != "tao.toml" {
            assert!(path == ".ruff.toml" || path == "ruff.toml", "blob_at asked for {path}");
            let ruff = if oid.as_str() == HEAD { ruff_now } else { ruff_base };
            return Ok(ruff.filter(|_| path == "ruff.toml").map(|text| text.as_bytes().to_vec()));
        }
        if oid.as_str() == HEAD {
            return Ok(now.map(|text| text.as_bytes().to_vec()));
        }
        assert_eq!(oid.as_str(), OID);
        match base {
            Base::BlobGitError => Err(git_error()),
            Base::NoFile => Ok(None),
            Base::NotUtf8 => Ok(Some(vec![b'v', 0xff, 0xfe])),
            Base::Text(text) => Ok(Some(text.as_bytes().to_vec())),
            Base::NoCommit | Base::RevGitError => panic!("blob_at must not be called"),
        }
    };
    let world = RulesWorld {
        toplevel: &toplevel,
        exists: &|_| true,
        read: &read,
        availability: &|_: &rules::Rule, _: &Path| Availability::Available,
        installed: &|_: Engine, _: &Path| Availability::Available,
        version: &|_: Engine, _: &Path| -> Option<String> { panic!("version must not be called") },
        now: &|| 0,
        rev_parse: &rev_parse,
        blob_at: &blob_at,
        commits_between: &|folder, from, to| {
            assert_eq!((folder, from.as_str(), to.as_str()), (Path::new("/repo"), OID, HEAD));
            if history { Ok(vec![Oid::parse(HEAD).unwrap()]) } else { Err(git_error()) }
        },
        commit_details: &|folder, id| {
            assert_eq!((folder, id.as_str()), (Path::new("/repo"), HEAD));
            Ok(details())
        },
        commit_signature: &|_, _| panic!("commit_signature must not be called: no [approvals]"),
        now_bytes: &|path| {
            if path == Path::new("/repo").join(".ruff.toml") {
                None
            } else if path == Path::new("/repo").join("ruff.toml") {
                ruff_now.map(|text| text.as_bytes().to_vec())
            } else {
                panic!("now_bytes asked for {}", path.display())
            }
        },
        no_file_rules: &|_: &RuleFile, _: &Path| -> Vec<engines::NoFileRule> {
            panic!("no_file_rules must not be called")
        },
        ruff_project_rule: &|_: &RuleFile, _: &Path| -> Result<Option<rules::Rule>, String> {
            panic!("ruff_project_rule must not be called")
        },
    };
    let args = RulesArgs { loosened: true, base: Some("v1".to_string()), json, ..RulesArgs::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_rules(&args, Path::new("/repo/src"), &world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn each_outcome_with_its_exit_and_text() {
    let rf = Path::new("/repo").join("tao.toml").display().to_string();
    let base_problems = format!(
        "{rf} (at v1):1:11  `version` must be 1, not 2  Write `version = 1`.\n\
         next: fix each problem listed for {rf} (at v1)\n"
    );
    let now_problems = format!(
        "{rf}:2:1  unknown key  Remove the key.\n\
         next: fix each problem listed for {rf}\n"
    );
    let loosened_one = format!(
        "rule file: {rf}\nbase: v1\nloosened (1):\n  rule_gone  lint-all  by Ana <ana@example.com> (c0ffee012345)\n\
         next: have each loosening above approved, or undo it in {rf}\n"
    );
    let loosened_none = format!("rule file: {rf}\nbase: v1\nloosened (0):\nnext: nothing to do\n");
    let rows: [(&str, Base, Option<&'static str>, bool, u8, &str, &str); 11] = [
        ("rev names nothing", Base::NoCommit, Some(ONE_RULE), true, 2, "",
         "cctao: base 'v1' does not name a commit\n\
          next: Pass a commit, branch or tag that exists, e.g. --base main.\n"),
        ("rev_parse git error", Base::RevGitError, Some(ONE_RULE), true, 2, "",
         "cctao: git could not resolve base 'v1': fatal: boom\n\
          next: Run cctao rules inside a git repository to use --base.\n"),
        ("blob_at git error", Base::BlobGitError, Some(ONE_RULE), true, 2, "",
         "cctao: git could not read tao.toml at base 'v1': fatal: boom\n\
          next: Run cctao rules inside a git repository to use --base.\n"),
        ("blob missing", Base::NoFile, Some(ONE_RULE), true, 2, "",
         "cctao: no rule file tao.toml at base 'v1'\n\
          next: Pass a --base that has tao.toml, or leave --loosened out.\n"),
        ("not UTF-8", Base::NotUtf8, Some(ONE_RULE), true, 2, "",
         "cctao: tao.toml at base 'v1' is not UTF-8 text\n\
          next: Pass a --base whose tao.toml is UTF-8 text, or leave --loosened out.\n"),
        ("base problems", Base::Text("version = 2\n"), None, true, 2, &base_problems, ""),
        ("now problems", Base::Text(ONE_RULE), None, true, 2, &now_problems, ""),
        ("commits since the base unreadable", Base::Text(ONE_RULE), Some("version = 1\n"), false, 2, "",
         "cctao: git could not read the commits since base 'v1': fatal: boom\n\
          next: Run cctao rules inside a git repository to use --base.\n"),
        ("rule check file unreadable", Base::Text(AST_RULE), Some(AST_RULE), true, 2, "",
         "cctao: rule shape: git could not read ../outside.yml at the base: fatal: boom\n\
          next: Keep each file a rule's check or config names inside the repository, or leave --loosened out.\n"),
        ("something loosened", Base::Text(ONE_RULE), Some("version = 1\n"), true, 1, &loosened_one, ""),
        ("nothing loosened", Base::Text(ONE_RULE), Some(ONE_RULE), true, 0, &loosened_none, ""),
    ];
    for (name, base, now, history, exit, out, err) in rows {
        assert_eq!(loosened(base, now, history), (exit, out.to_string(), err.to_string()), "{name}");
    }
}

const WIN_TAO: &str = r#"version = 1
settings_win = "tao"
[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
"#;

const RUFF_RULE: &str = r#"version = 1
[[rule]]
id = "lines"
engine = "ruff"
check = "E501"
fix = "Shorten the line."
"#;

#[test]
fn settings_win_and_the_project_ruff_settings_are_listed() {
    let rf = Path::new("/repo").join("tao.toml").display().to_string();
    let next = format!("next: have each loosening above approved, or undo it in {rf}\n");
    let win_text = format!(
        "rule file: {rf}\nbase: v1\nloosened (1):\n  settings_win_changed  settings_win  before: project  after: tao  \
         by Ana <ana@example.com> (c0ffee012345)\n{next}"
    );
    let ruff_text = format!(
        "rule file: {rf}\nbase: v1\nloosened (1):\n  config_file_changed  lines  after: ruff.toml  \
         by Ana <ana@example.com> (c0ffee012345)\n{next}"
    );
    let ruff_none = format!("rule file: {rf}\nbase: v1\nloosened (0):\nnext: nothing to do\n");
    let rows: [(&str, &'static str, &'static str, [Option<&'static str>; 2], u8, String); 3] = [
        ("settings_win project to tao", ONE_RULE, WIN_TAO, [None, None], 1, win_text),
        ("ruff.toml beside the rule file changed", RUFF_RULE, RUFF_RULE, [Some("a = 1\n"), Some("a = 2\n")], 1,
         ruff_text),
        ("ruff.toml unchanged", RUFF_RULE, RUFF_RULE, [Some("a = 1\n"), Some("a = 1\n")], 0, ruff_none),
    ];
    for (name, base, now, ruff, exit, out) in rows {
        assert_eq!(loosened_with(Base::Text(base), Some(now), true, ruff, false), (exit, out, String::new()), "{name}");
    }
    let (exit, out, err) = loosened_with(Base::Text(ONE_RULE), Some(WIN_TAO), true, [None, None], true);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((exit, err.as_str()), (1, ""));
    assert_eq!(value["loosened"][0]["kind"], "settings_win_changed");
    assert_eq!((&value["loosened"][0]["before"], &value["loosened"][0]["after"]), (&"project".into(), &"tao".into()));
    let (_, out, _) = loosened_with(Base::Text(RUFF_RULE), Some(RUFF_RULE), true, [Some("a"), Some("b")], true);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((&value["loosened"][0]["kind"], &value["loosened"][0]["about"]),
               (&"config_file_changed".into(), &"lines".into()));
    assert_eq!(value["loosened"][0]["after"], "ruff.toml");
}

#[test]
fn loosened_json_escapes_controls_in_exception_text() {
    let now = r#"version = 1
[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
[[exception]]
rule = "lint-all"
path = "src/a.rs"
what = "x\u007f\u009by"
reason = "legacy"
approved = "Bob"
expires = "2099-12-31"
"#;
    let (exit, out, err) = loosened_with(Base::Text(ONE_RULE), Some(now), true, [None, None], true);
    assert_eq!((exit, err.as_str()), (1, ""));
    assert!(out.contains("\\u007f"));
    assert!(out.contains("\\u009b"));
    assert!(!out.contains('\u{7f}'));
    assert!(!out.contains('\u{9b}'));
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["loosened"][0]["kind"], "exception_added");
    assert_eq!(value["loosened"][0]["after"], "src/a.rs (x\u{7f}\u{9b}y)");
}
