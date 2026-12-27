// codechi:test zut
use super::{ripgrep_search, RIPGREP};
use crate::host::Host;
use crate::types::{ParseError, Stop};
use ports::{Output, ProcError};
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn ripgrep_search_reads_each_batch_in_order() {
    for (name, files, runs, expected) in [
        ("empty", vec![], 0, Ok(vec![])),
        ("split", vec![PathBuf::from("b".repeat(32_767)), "a".into()], 2, Ok(vec![b'B', b'A'])),
        ("combined paths exceed limit", vec!["b".repeat(16_384).into(), "a".repeat(16_384).into()], 2,
            Ok(vec![b'B', b'A'])),
        ("reader reason", vec!["empty".into()], 1, Err(Stop::Failed { code: Some(0), stderr: "empty".into() })),
        ("read error", vec!["bad".into()], 1, Err(Stop::Failed { code: Some(2), stderr: "rg failed".into() })),
        ("spawn error", vec!["spawn".into()], 1,
            Err(Stop::Failed { code: None, stderr: "rg: could not run: denied".into() })),
        ("second batch fails", vec!["a".repeat(32_767).into(), "bad".into(), "c".repeat(32_767).into()], 2,
            Err(Stop::Failed { code: Some(2), stderr: "rg failed".into() })),
    ] {
        let calls = Cell::new(0);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|cmd| {
                calls.set(calls.get() + 1);
                let path = cmd.args.last().unwrap().to_str().unwrap();
                if path == "spawn" {
                    return Err(ProcError::Spawn { program: "rg".into(), io: std::io::Error::other("denied") });
                }
                Ok(if path == "empty" {
                    Output { code: Some(0), stdout: vec![], stderr: vec![] }
                } else if path == "bad" {
                    Output { code: Some(2), stdout: vec![], stderr: "rg failed".into() }
                } else {
                    Output { code: Some(0), stdout: path.as_bytes().to_vec(), stderr: vec![] }
                })
            },
            on_path: &|_| unreachable!(), raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(),
            base: None, only: &[], settings: &[],
        };
        let result = ripgrep_search(&RIPGREP, "x", false, &files, Path::new("repo"), &host, &|out| {
            out.stdout.first().map(u8::to_ascii_uppercase).ok_or_else(|| ParseError { why: "empty".into() })
        });
        assert_eq!(calls.get(), runs, "{name}");
        assert_eq!(result, expected, "{name}");
    }
}
