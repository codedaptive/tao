// codechi:test zut
use super::{line_refs_files_of, run_line_refs_with, GIT};
use crate::host::Host;
use crate::ripgrep::read_ripgrep_lines;
use crate::types::{Hit, Stop};
use procio::Output;
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::path::Path;

#[test]
fn run_line_refs_with_checks_params_and_base_before_reading() {
    let folder = Path::new("/no/such/engines-zut-git-folder");
    let rs = "extensions = [\"rs\"]";
    let two = r#"{"type":"match","data":{"path":{"text":"docs/a.md"},"lines":{"text":"see x.rs:5 and y.rs:9\n"},"line_number":3,"absolute_offset":8,"submatches":[{"match":{"text":" x.rs:5"},"start":3,"end":10},{"match":{"text":" y.rs:9"},"start":14,"end":21}]}}"#;
    let one = r#"{"type":"match","data":{"path":{"text":"docs/a.md"},"lines":{"text":"see x.rs:5 and y.rs:9\n"},"line_number":3,"absolute_offset":8,"submatches":[{"match":{"text":" x.rs:5"},"start":3,"end":10}]}}"#;
    let cases = [
        (
            "params before base", "extensions = [\"\"]", true, false, "", "", false,
            Err(Stop::Failed { code: None, stderr: "git param extensions: an extension is empty".into() }),
        ),
        (
            "base required before reading", rs, true, false, "", "", false,
            Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }),
        ),
        ("two references", rs, false, true, two, "", false, Ok(vec![
            Hit { path: RelPath::new("docs/a.md"), line: Some(3), col: None, what: "x.rs:5: past the end of x.rs (0 lines)".into() },
            Hit { path: RelPath::new("docs/a.md"), line: Some(3), col: None, what: "y.rs:9: past the end of y.rs (0 lines)".into() },
        ])),
        ("git failure before missing rg", rs, false, false, "", "", true,
            Err(Stop::Failed { code: Some(128), stderr: "fatal: git listing failed".into() })),
        ("only submatches are references", rs, false, true, one, "", false, Ok(vec![
            Hit { path: RelPath::new("docs/a.md"), line: Some(3), col: None, what: "x.rs:5: past the end of x.rs (0 lines)".into() },
        ])),
    ];
    let mut failed = Vec::new();
    for (name, params, only_with_base, available, found, counted, list_fails, want) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let text = format!(
            "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"line_refs\"\nfix = \"f\"\npaths = [\"docs/**\"]\nonly_with_base = {only_with_base}\nparams = {{ {params} }}\n"
        );
        let rule = RuleFile::parse(&text, folder).unwrap().rules.remove(0);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|_| unreachable!("{name}"), on_path: &|program| {
                assert!(!only_with_base, "{name}");
                assert_eq!(program, "rg", "{name}");
                available
            },
            raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[],
        };
        let lines = |stdout: &str| read_ripgrep_lines(&Output {
            code: Some(if stdout.is_empty() { 1 } else { 0 }), stdout: stdout.into(), stderr: vec![],
        }).unwrap();
        let got = run_line_refs_with(
            &|_| {
                assert!(!only_with_base, "{name}");
                if list_fails {
                    Err(Stop::Failed { code: Some(128), stderr: "fatal: git listing failed".into() })
                } else {
                    Ok(vec![RelPath::new("x.rs"), RelPath::new("y.rs")])
                }
            },
            &|_, paths, _, _, _, _| Ok(line_refs_files_of(vec![lines(found)], vec![lines(counted)], paths)),
            &|_, _, _| unreachable!("{name}"), |_, _, _| Some("15.2.0".into()), &GIT, &rule, folder, &host,
        );
        assert_eq!(got, want, "{name}");
        assert_eq!(host.raw_chars.get(), None, "{name}");
        }));
        if result.is_err() {
            eprintln!("{name}: FAILED");
            failed.push(name);
        } else {
            eprintln!("{name}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
