// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::read_history_tests::{details, id};
use crate::app::{approval_check_at::approval_check_at, commit_reads::CommitReads, BaseError, RulesWorld};
use ports::RepoError;
use rules::RuleFile;
use std::path::Path;

pub(super) const POLICY: &str = "version = 1\n[approvals]\nby = 'signature'\n";
pub(super) const CHANGE: &str = "version = 1
[approvals]
by = 'signature'
[[rule]]
id = 'q'
engine = 'ruff'
check = 'F401'
fix = 'Remove it.'
[[exception]]
rule = 'q'
path = 'a.py'
reason = 'legacy'
approved = 'Ann <ann@example.org>'
expires = '2099-12-31'
";

pub(super) fn signed_world() -> RulesWorld<'static> {
    RulesWorld {
        rev_parse: &|_, _| Ok(Some(id("b"))),
        commits_between: &|_, _, _| Ok(vec![id("b")]),
        commit_details: &|_, _| Ok(details(Some(id("a").as_str()))),
        commit_signature: &|_, _| Err(RepoError::Failed { message: "signature-error".into(), exit_status: None }),
        blob_at: &|_, oid, _| {
            let text = if *oid == id("a") { POLICY } else { CHANGE };
            Ok(Some(text.as_bytes().to_vec()))
        },
        ..RulesWorld::real(real_ports(), real_clock())
    }
}

#[test]
fn conditions_approval_errors() {
    let world = signed_world();
    let now = RuleFile::parse(CHANGE, Path::new(".")).unwrap();
    for case in ["lookup-error", "HEAD names no commit", "history-error", "signature-error"] {
        let reads = CommitReads {
            commits_between: &|folder, base, head| {
                if case == "history-error" { return Err(RepoError::Failed { message: "history-error".into(), exit_status: None }); }
                (world.commits_between)(folder, base, head)
            },
            commit_details: world.commit_details, commit_signature: world.commit_signature, blob_at: world.blob_at,
        };
        let rev = |folder: &Path, name: &str| {
            assert_eq!((folder, name), (Path::new("."), "HEAD"), "bare filename");
            match case {
                "lookup-error" => Err(RepoError::Failed { message: "lookup-error".into(), exit_status: None }),
                "HEAD names no commit" => Ok(None),
                _ => Ok(Some(id("b"))),
            }
        };
        let got = approval_check_at(&reads, &rev, Path::new("tao.toml"), &now, &id("a"), "v1");
        let Err(BaseError::Usage(error)) = got else { panic!("{case}") };
        assert!(error.what.contains("v1") && error.what.contains(case), "{case}: {}", error.what);
    }
}
