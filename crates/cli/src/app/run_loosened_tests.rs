//! Unit tests for run_loosened.rs: each way the base, now or the commits since the base cannot be read, as printed with its
//! exit, and exit 0 and 1 with their `next:` text and who made the loosening, with git, the disk and the clock as
//! closures and rule files parsed from literal TOML. The real git, `--json` and every reachable kind are in
//! tests/world/rules_loosened_real.rs and tests/world/approvals_real.rs.

use super::run_rules;
use super::RulesWorld;
use crate::RulesArgs;
use engines::Availability;
use ccvcslib::{CommitDetails, Person, Revision, VcsError, VcsFailure};
use report::Oid;
use rules::{Engine, Problem, RuleFile};
use std::path::{Path, PathBuf};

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

/// What git answers for the base: each arm read_base_rule_file takes.
#[derive(Clone, Copy)]
enum Base {
    NoCommit,
    RevGitError,
    BlobGitError,
    NoFile,
    NotUtf8,
    Text(&'static str),
}

fn git_error() -> VcsError {
    VcsError::Failed(VcsFailure { message: "fatal: boom".into(), exit_status: Some(128) })
}

/// The commit HEAD names: the one commit since the base, by Ana, whose rule file is now's and whose only parent is the
/// base.
const HEAD: &str = "c0ffee0123456789abcdef0123456789abcdef01";

fn details() -> CommitDetails {
    let person = Person { name: "Ana".into(), email: "ana@example.com".into(), date: "0 +0000".into() };
    CommitDetails {
        tree: Revision("4b825dc642cb6eb9a060e54bf8d69288fbee4904".into()),
        parents: vec![Revision(OID.into())],
        author: person.clone(),
        committer: person,
        message: "loosen\n".into(),
    }
}

/// Runs `cctao rules --loosened --base v1` in /repo/src, the repository top /repo; `now` is the working rule file's
/// text, or None for a file with one problem, and HEAD's; `history` false when git cannot list the commits since the
/// base. (exit, out, err).
fn loosened(base: Base, now: Option<&'static str>, history: bool) -> (u8, String, String) {
    let toplevel = |cwd: &Path| -> Result<PathBuf, VcsError> {
        assert_eq!(cwd, Path::new("/repo/src"));
        Ok(PathBuf::from("/repo"))
    };
    let read = |path: &Path| -> Result<RuleFile, Vec<Problem>> {
        assert_eq!(path, Path::new("/repo/tao.toml"));
        match now {
            Some(text) => Ok(RuleFile::parse(text, Path::new("/repo")).unwrap()),
            None => Err(vec![Problem { line: 2, col: 1, what: "unknown key".into(), fix: "Remove the key.".into() }]),
        }
    };
    let rev_parse = |folder: &Path, rev: &str| -> Result<Option<Oid>, VcsError> {
        assert_eq!(folder, Path::new("/repo"));
        match (rev, base) {
            ("HEAD", _) => Ok(Oid::parse(HEAD)),
            ("v1", Base::NoCommit) => Ok(None),
            ("v1", Base::RevGitError) => Err(git_error()),
            ("v1", _) => Ok(Oid::parse(OID)),
            _ => panic!("rev_parse asked for {rev}"),
        }
    };
    let blob_at = |folder: &Path, oid: &Oid, path: &str| -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(folder, Path::new("/repo"));
        if path == "../outside.yml" {
            assert_eq!(oid.as_str(), OID);
            return Err(git_error());
        }
        assert_eq!(path, "tao.toml");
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
        availability: &|_: Engine, _: &Path| Availability::Available,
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
        now_bytes: &|_| panic!("now_bytes must not be called: no rule names a file"),
        // --loosened never judges no-file rules.
        no_file_rules: &|_: &RuleFile, _: &Path| -> Vec<engines::NoFileRule> {
            panic!("no_file_rules must not be called")
        },
    };
    let args = RulesArgs { loosened: true, base: Some("v1".to_string()), ..RulesArgs::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_rules(&args, Path::new("/repo/src"), &world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn each_outcome_with_its_exit_and_text() {
    // The rule file as cctao prints it: `/repo` joined with `tao.toml`, `/repo/tao.toml` on unix.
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
