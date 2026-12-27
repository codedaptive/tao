// codechi:test zut
use super::{run_sqlfluff, SQLFLUFF};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, FileError, Output, ProcError, RepoError};
use ports_fakes::{FakeFiles, FilesOp, RepoCall};
use rules::{Engine, RelPath, Rule};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

#[test]
fn run_sqlfluff_selects_inputs_and_sets_home_before_launch() {
    let top = Path::new(FAKE_TOP);
    let folder = top.join("db");
    let repo = || fake_copy(&["db/q.sql"]);
    let files = || FakeFiles::new().with_file(folder.join("q.sql"), "SELECT 1;");
    let rule = Rule::new("r", Engine::Sqlfluff, "LT01");
    let clean = Some(r#"[{"filepath":"q.sql","violations":[]}]"#);
    for (label, repo, files, only, report, homes, expected) in [
        (
            "listing error",
            repo().with_failure(RepoCall::TrackedEntries, RepoError::Failed { message: "bad index".into(), exit_status: Some(128) }),
            files(), vec![], clean, vec![], Err(Stop::Failed { code: Some(128), stderr: "bad index".into() }),
        ),
        (
            "selection misses SQL", repo(), files(), vec![RelPath::new("other.sql")], clean, vec![],
            Err(Stop::NoFiles { why: "no file of the rule under the paths given".into() }),
        ),
        ("repository home", repo(), files(), vec![], clean, vec![top.to_owned()], Ok(vec![])),
        (
            "rule folder home after listing", repo(), files().with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound),
            vec![], clean, vec![folder.clone()], Ok(vec![]),
        ),
        (
            "unreadable report", repo(), files(), vec![], Some("not json"), vec![top.to_owned()],
            Err(Stop::Failed { code: Some(0), stderr: "sqlfluff printed no JSON report: not json".into() }),
        ),
        (
            "spawn error", repo(), files(), vec![], None, vec![top.to_owned()],
            Err(Stop::Failed { code: None, stderr: "sqlfluff: could not run: denied".into() }),
        ),
    ] {
        let launched = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| {
            let (_, home) = cmd.env.iter().find(|(key, _)| key == "HOME").expect(label);
            launched.borrow_mut().push(PathBuf::from(home));
            match report {
                Some(text) => Ok(Output { code: Some(0), stdout: text.as_bytes().to_vec(), stderr: vec![] }),
                None => Err(ProcError::Spawn { program: cmd.program.clone(), io: std::io::Error::other("denied") }),
            }
        };
        let host = Host {
            ports: EnginePorts { repo: &repo, files: &files, ..fake_ports() },
            run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Cell::new(vec![]), uncertain: &Default::default(), base: None, only: &only, settings: &[],
        };
        assert_eq!(run_sqlfluff(&SQLFLUFF, &rule, &folder, &host), expected, "{label}");
        assert_eq!(launched.into_inner(), homes, "{label}");
    }
    let label = "two 17,000-character SQL stems exceed 32,767 together";
    let names = ["a", "b"].map(|prefix| format!("{prefix}{}.sql", "a".repeat(17_000)));
    let repo = fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(top.join(&names[0]), "").with_file(top.join(&names[1]), "");
    let calls = Cell::new(0);
    let run = |cmd: &Cmd| {
        let i = calls.get();
        calls.set(i + 1);
        assert_eq!(cmd.args[cmd.args.len() - 2], "--", "{label}");
        assert_eq!(cmd.args.last().unwrap().to_str(), Some(names[i].as_str()), "{label}");
        let report = serde_json::json!([{"filepath": names[i], "violations": [{
            "code":"LT01", "description":"spacing", "start_line_no":1, "start_line_pos":1
        }]}]);
        Ok(Output { code: Some(1), stdout: report.to_string().into_bytes(), stderr: vec![] })
    };
    let host = Host {
        ports: EnginePorts { repo: &repo, files: &files, ..fake_ports() },
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Cell::new(vec![]), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = run_sqlfluff(&SQLFLUFF, &rule, top, &host).expect(label);
    assert_eq!(calls.get(), 2, "{label}");
    assert_eq!(hits.into_iter().map(|hit| hit.path).collect::<Vec<_>>(), names.each_ref().map(|name| RelPath::new(name)), "{label}");
}
