// codechi:test rit
//! Unit tests for run_co_change_with.rs with a fake reader of the change and a fake host: a finding and a clean change,
//! no base, each param the flow cannot read, a reader's stop, and what the reader is told to keep. No git runs; every
//! expected text is written out from the contract.

use super::{run_co_change_with, GIT};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, Rule, RuleFile};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

type Files = Vec<(RelPath, Option<u32>)>;

const FOLDER: &str = "/no/such/engines-zut-git-folder";
const PARAMS: &str = "changed = [\"**/*.rs\"], with = [\"docs/INTERFACE.md\"]";

fn rule(params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"co_change\"\nfix = \"f\"\npaths = [\"src/**\", \"docs/**\"]\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

fn files(given: &[(&str, Option<u32>)]) -> Result<Files, Stop> {
    Ok(given.iter().map(|(path, line)| (RelPath::new(path), *line)).collect())
}

/// `run_co_change_with` on `rule` with the reader giving `given` and the host carrying `base`; also each (folder,
/// base) the reader was asked for, the programs the host ran and what `raw_chars` holds after.
fn run(rule: &Rule, base: Option<&str>, given: Result<Files, Stop>) -> (Result<Vec<Hit>, Stop>, Vec<(PathBuf, String)>, usize, Option<usize>) {
    let asked = RefCell::new(Vec::new());
    let read = |folder: &Path, base: &str, _: &dyn Fn(&RelPath) -> bool| {
        asked.borrow_mut().push((folder.to_path_buf(), base.to_string()));
        given.clone()
    };
    let ran = Cell::new(0);
    let host_run = |_: &Cmd| -> Result<Output, ProcError> {
        ran.set(ran.get() + 1);
        Ok(Output { code: Some(0), stdout: Vec::new(), stderr: Vec::new() })
    };
    let raw_chars = Cell::new(None);
    let host = Host { run: &host_run, on_path: &|_| true, raw_chars: &raw_chars, skipped: &Default::default(), base, only: &[] };
    let got = run_co_change_with(&read, &GIT, rule, Path::new(FOLDER), &host);
    (got, asked.into_inner(), ran.get(), raw_chars.get())
}

#[test]
fn a_change_is_judged_by_its_changed_and_with_files() {
    let what = "2 file(s) matching changed changed since the base (src/lib.rs and 1 more), and no file matching with did (docs/INTERFACE.md)";
    let cases = [
        (
            "a finding",
            files(&[("docs/SPEC.md", Some(1)), ("src/lib.rs", Some(4)), ("src/main.rs", None)]),
            vec![Hit { path: RelPath::new("src/lib.rs"), line: Some(4), col: None, what: what.to_string() }],
        ),
        ("clean", files(&[("docs/INTERFACE.md", Some(2)), ("src/lib.rs", Some(4))]), vec![]),
    ];
    for (name, given, want) in cases {
        let (got, asked, ran, raw_chars) = run(&rule(PARAMS), Some("abc123"), given);
        assert_eq!(got, Ok(want), "{name}");
        assert_eq!(asked, vec![(PathBuf::from(FOLDER), "abc123".to_string())], "{name}");
        assert_eq!((ran, raw_chars), (0, None), "{name}");
    }
}

#[test]
fn no_base_is_not_available_and_the_change_is_not_read() {
    let (got, asked, ran, raw_chars) = run(&rule(PARAMS), None, files(&[("src/lib.rs", Some(1))]));
    assert_eq!(got, Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".to_string() }));
    assert!(asked.is_empty(), "{asked:?}");
    assert_eq!((ran, raw_chars), (0, None));
}

#[test]
fn a_param_the_flow_cannot_read_fails_before_the_change_is_read() {
    let cases = [
        ("with = [\"docs/INTERFACE.md\"]", "git param changed: a git rule needs it"),
        ("changed = [\"**/*.rs\"], with = []", "git param with: must be a list of glob strings"),
    ];
    for (params, want) in cases {
        let (got, asked, ran, _) = run(&rule(params), Some("abc123"), files(&[("src/lib.rs", Some(1))]));
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: want.to_string() }), "{params}");
        assert!(asked.is_empty(), "{params}: {asked:?}");
        assert_eq!(ran, 0, "{params}");
    }
}

#[test]
fn the_readers_stop_is_the_rules() {
    let stop = Stop::Failed { code: None, stderr: "abc123: not a revision in this repository".to_string() };
    let (got, _, ran, raw_chars) = run(&rule(PARAMS), Some("abc123"), Err(stop));
    assert_eq!(got, Err(Stop::Failed { code: None, stderr: "abc123: not a revision in this repository".to_string() }));
    assert_eq!((ran, raw_chars), (0, None));
}

#[test]
fn the_reader_keeps_only_changed_files_the_rule_covers() {
    // The rule's paths are src/** and docs/**, and `changed` is **/*.rs, so of these only the first two are kept.
    let listed = ["src/a.rs", "docs/x.rs", "docs/INTERFACE.md", "lib/b.rs", "src/c.md"];
    let kept: RefCell<Vec<&str>> = RefCell::new(Vec::new());
    let read = |_: &Path, _: &str, keep: &dyn Fn(&RelPath) -> bool| {
        kept.borrow_mut().extend(listed.iter().filter(|path| keep(&RelPath::new(path))));
        files(&[])
    };
    let host = Host { run: &|_| unreachable!(), on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: Some("abc123"), only: &[] };
    let got = run_co_change_with(&read, &GIT, &rule(PARAMS), Path::new(FOLDER), &host);
    assert_eq!(got, Ok(vec![]));
    assert_eq!(kept.into_inner(), vec!["src/a.rs", "docs/x.rs"]);
}
