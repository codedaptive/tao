// codechi:test zut
use super::{ripgrep_search, BUDGET, RIPGREP};
use crate::host::Host;
use crate::types::{ParseError, Stop};
use procio::Output;
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn ripgrep_search_reads_each_batch_in_order() {
    for (name, files, expected) in [
        ("empty", vec![], Ok(vec![])),
        ("split", vec![PathBuf::from("b".repeat(BUDGET)), "a".into()], Ok(vec![b'B', b'A'])),
        ("reader reason", vec!["empty".into()], Err(Stop::Failed { code: Some(0), stderr: "empty".into() })),
        ("read error", vec!["bad".into()], Err(Stop::Failed { code: Some(2), stderr: "rg failed".into() })),
    ] {
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|cmd| {
                assert!(!files.is_empty());
                let path = cmd.args.last().unwrap().to_str().unwrap();
                Ok(if path == "empty" {
                    Output { code: Some(0), stdout: vec![], stderr: vec![] }
                } else if path == "bad" {
                    Output { code: Some(2), stdout: vec![], stderr: "rg failed".into() }
                } else {
                    Output { code: Some(0), stdout: path.as_bytes().to_vec(), stderr: vec![] }
                })
            },
            on_path: &|_| unreachable!(), raw_chars: &Cell::new(None), skipped: &Default::default(),
            base: None, only: &[],
        };
        let result = ripgrep_search(&RIPGREP, "x", false, &files, Path::new("repo"), &host, &|out| {
            out.stdout.first().map(u8::to_ascii_uppercase).ok_or_else(|| ParseError { why: "empty".into() })
        });
        assert_eq!(result, expected, "{name}");
    }
}
