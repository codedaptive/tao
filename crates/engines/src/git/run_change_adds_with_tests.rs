// codechi:test rit
use super::{run_change_adds_with, GIT};
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

type Files = Vec<(RelPath, Vec<(u32, String)>)>;

const FOLDER: &str = "/no/such/engines-zut-git-folder";
const PARAMS: &str = r#"changed = ["**/*.md"], adds = ["^version: "]"#;

fn rule(params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"change_adds\"\nfix = \"f\"\npaths = [\"docs/**\"]\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

fn run(params: &str, base: Option<&str>, given: Result<Files, Stop>) -> (Result<Vec<Hit>, Stop>, usize) {
    let asked = Cell::new(0);
    let read = |folder: &Path, revision: &str, keep: &dyn Fn(&RelPath) -> bool| {
        asked.set(asked.get() + 1);
        assert_eq!(folder, Path::new(FOLDER));
        assert_eq!(revision, "abc123");
        assert!(keep(&RelPath::new("docs/a.md")));
        assert!(!keep(&RelPath::new("docs/a.rs")));
        assert!(!keep(&RelPath::new("src/a.md")));
        given.clone()
    };
    let raw_chars = Cell::new(None);
    let host = Host { run: &|_| unreachable!(), on_path: &|_| true, raw_chars: &raw_chars, skipped: &Default::default(), base, only: &[] };
    let got = run_change_adds_with(&read, &GIT, &rule(params), Path::new(FOLDER), &host);
    assert_eq!(raw_chars.get(), None);
    (got, asked.get())
}

#[test]
fn a_pattern_is_judged_on_the_lines_the_reader_gives() {
    let hit = Hit {
        path: RelPath::new("docs/a.md"),
        line: Some(7),
        col: None,
        what: "changed since the base without adding a line matching ^version: ".into(),
    };
    for (text, want) in [("title: new", vec![hit]), ("version: 2", vec![])] {
        let files = vec![(RelPath::new("docs/a.md"), vec![(7, text.to_string())])];
        assert_eq!(run(PARAMS, Some("abc123"), Ok(files)), (Ok(want), 1), "{text}");
    }
}

#[test]
fn no_base_is_not_available_and_the_change_is_not_read() {
    let want = Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() };
    assert_eq!(run(PARAMS, None, Ok(vec![])), (Err(want), 0));
}

#[test]
fn bad_params_fail_before_the_base_is_required_or_the_change_is_read() {
    let missing = Stop::Failed { code: None, stderr: "git param adds: a git rule needs it".into() };
    assert_eq!(run(r#"changed = ["**/*.md"]"#, None, Ok(vec![])), (Err(missing), 0));
    let (got, asked) = run(r#"changed = ["**/*.md"], adds = ["("]"#, Some("abc123"), Ok(vec![]));
    assert_eq!(asked, 0);
    let Err(Stop::Failed { code: None, stderr }) = got else { panic!("{got:?}") };
    assert!(stderr.starts_with("git param adds: bad pattern: "), "{stderr}");
}

#[test]
fn the_readers_stop_is_the_rules() {
    let stop = Stop::Failed { code: None, stderr: "abc123: not a revision in this repository".into() };
    assert_eq!(run(PARAMS, Some("abc123"), Err(stop.clone())), (Err(stop), 1));
}
