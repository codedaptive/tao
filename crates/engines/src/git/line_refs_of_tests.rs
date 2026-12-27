// codechi:test zut
use super::{line_refs_of, LineRefsFiles};
use crate::host::Host;
use crate::ripgrep::RipgrepMatch;
use procio::Output;
use rules::RelPath;
use std::cell::Cell;
use std::path::Path;

#[test]
fn line_refs_of_searches_kept_files_and_counts_extension_targets() {
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|cmd| {
            let args: Vec<_> = cmd.args.iter().map(|arg| arg.to_str().unwrap()).collect();
            let stdout = match args.as_slice() {
                ["--json", "--no-config", "-e", "a.rs:2", "--", "docs/a.md", "docs/b.rs"] =>
                    r#"{"type":"match","data":{"path":{"text":"docs/a.md"},"lines":{"text":"a.rs:2\n"},"line_number":7,"submatches":[{"match":{"text":"a.rs:2"}}]}}"#,
                ["--json", "--no-config", "-e", "^", "--", "a.rs", "docs/b.rs"] =>
                    r#"{"type":"match","data":{"path":{"text":"a.rs"},"lines":{"text":"x"},"line_number":1,"submatches":[{"match":{"text":""}}]}}"#,
                _ => panic!("unexpected search: {args:?}"),
            };
            Ok(Output { code: Some(0), stdout: stdout.into(), stderr: vec![] })
        },
        on_path: &|_| unreachable!(), raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(),
        base: None, only: &[], settings: &[],
    };
    let paths = ["a.rs", "docs/a.md", "docs/b.rs", "other.txt"].map(RelPath::new);
    let keep = |path: &RelPath| path.as_str().starts_with("docs/");
    assert_eq!(line_refs_of(Path::new("repo"), paths.into(), &keep, &["rs".into()], "a.rs:2", &host), Ok(LineRefsFiles {
        cited: vec![RipgrepMatch {
            path: RelPath::new("docs/a.md"), line: 7, text: "a.rs:2\n".into(), submatches: vec!["a.rs:2".into()],
        }],
        counts: vec![(RelPath::new("a.rs"), Some(1)), (RelPath::new("docs/b.rs"), Some(0))],
    }));
}

#[test]
fn line_refs_requires_rg_for_citations_and_targets() {
    for (name, keep) in [("notes.md", true), ("source.rs", false), ("source.rs.bak", false)] {
        let got = crate::check_host::check_host(crate::fake_ports::fake_ports(), None, |host| {
            line_refs_of(Path::new("repo"), vec![RelPath::new(name)], &|_| keep, &["rs".into()], "x", host)
        });
        let expected = if name == "source.rs.bak" { Ok(LineRefsFiles::default()) }
            else { Err(crate::types::Stop::NotOnPath { program: "rg".into() }) };
        assert_eq!(got, expected, "{name}");
    }
}
