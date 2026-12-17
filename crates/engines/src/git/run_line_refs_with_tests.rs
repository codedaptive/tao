// codechi:test zut
use super::{run_line_refs_with, LineRefsFiles, GIT};
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::path::Path;

fn hit(path: &str, line: u32, what: &str) -> Hit {
    Hit { path: RelPath::new(path), line: Some(line), col: None, what: what.into() }
}

#[test]
fn run_line_refs_with_checks_citations_in_scope() {
    let folder = Path::new("/no/such/engines-zut-git-folder");
    let params = "extensions = [\"rs\"]";
    let cases = [
        (
            "params before base", "extensions = [\"\"]", true, None,
            Err(Stop::Failed { code: None, stderr: "git param extensions: an extension is empty".into() }),
        ),
        (
            "base required before reading", params, true, None,
            Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }),
        ),
        (
            "base alone does not narrow the scan", params, false, Some("abc123"),
            Ok(vec![
                hit("docs/a.md", 1, "gone.rs:1: no file matches gone.rs"),
                hit("docs/a.md", 1, "a.rs:0: line 0 names no line"),
                hit("docs/a.md", 2, "a.rs:3-2: the range runs backwards"),
                hit("docs/a.md", 3, "a.rs:2-4: past the end of src/a.rs (3 lines)"),
                hit("docs/b.md", 1, "b.rs:8: past the end of every file it can mean (2 files)"),
            ]),
        ),
        (
            "only added lines in changed files", params, true, Some("abc123"),
            Ok(vec![hit("docs/a.md", 2, "a.rs:3-2: the range runs backwards")]),
        ),
    ];
    for (name, params, only_with_base, base, want) in cases {
        let text = format!(
            "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"line_refs\"\nfix = \"f\"\npaths = [\"docs/**\"]\nonly_with_base = {only_with_base}\nparams = {{ {params} }}\n"
        );
        let rule = RuleFile::parse(&text, folder).unwrap().rules.remove(0);
        let read_called = Cell::new(false);
        let read = |root: &Path, keep: &dyn Fn(&RelPath) -> bool, extensions: &[String]| {
            assert_eq!(root, folder, "{name}");
            assert_eq!(extensions, ["rs"], "{name}");
            assert!(keep(&RelPath::new("docs/a.md")), "{name}");
            assert!(!keep(&RelPath::new("src/a.rs")), "{name}");
            read_called.set(true);
            Ok(LineRefsFiles {
                cited: vec![
                    (RelPath::new("docs/a.md"), "gone.rs:1 a.rs:0\na.rs:3-2 b.rs:6\na.rs:2-4".into()),
                    (RelPath::new("docs/b.md"), "b.rs:8".into()),
                ],
                counts: vec![
                    (RelPath::new("src/a.rs"), 3),
                    (RelPath::new("src/b.rs"), 2),
                    (RelPath::new("tests/b.rs"), 6),
                ],
            })
        };
        let change = |root: &Path, revision: &str, keep: &dyn Fn(&RelPath) -> bool| {
            assert!(only_with_base && read_called.get(), "{name}");
            assert_eq!((root, revision), (folder, "abc123"), "{name}");
            assert!(keep(&RelPath::new("docs/a.md")), "{name}");
            assert!(!keep(&RelPath::new("src/a.rs")), "{name}");
            Ok(vec![(RelPath::new("docs/a.md"), vec![2..3, 5..7])])
        };
        let host = Host {
            run: &|_| unreachable!("{name}"), on_path: &|_| unreachable!("{name}"), raw_chars: &Cell::new(None),
            skipped: &Default::default(), base, only: &[],
        };
        assert_eq!(run_line_refs_with(&read, &change, &GIT, &rule, folder, &host), want, "{name}");
        assert_eq!(read_called.get(), want.is_ok(), "{name}");
        assert_eq!(host.raw_chars.get(), None, "{name}");
    }
}
