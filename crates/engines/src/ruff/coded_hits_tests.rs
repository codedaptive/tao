// codechi:test zut
use super::coded_hits;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics() {
    let rows: [(&str, &[u8], &[u8], Result<Vec<(String, Hit)>, ParseError>); 6] = [
        ("captured", include_bytes!("fixtures/e711_and_f401.json"), b"", Ok(vec![
            ("F401".into(), Hit { path: RelPath::new("example.py"), line: Some(1), col: Some(8), what: "`os` imported but unused".into() }),
            ("E711".into(), Hit { path: RelPath::new("example.py"), line: Some(3), col: Some(13), what: "Comparison to `None` should be `cond is None`".into() }),
        ])),
        ("null and outside", br#"[{"code":null,"filename":"/work/project/cap-ruff/a.py","location":{"row":1,"column":1},"message":"syntax"},{"code":"F401","filename":"/outside/a.py","location":{"row":1,"column":1},"message":"unused"}]"#, b"", Ok(vec![])),
        ("omitted code", br#"[
            {"filename":"a.py","location":{"row":1,"column":1},"message":"syntax"},
            {"code":"F401","filename":"b.py","location":{"row":2,"column":8},"message":"unused"}
        ]"#, b"", Ok(vec![("F401".into(), Hit { path: RelPath::new("b.py"), line: Some(2), col: Some(8), what: "unused".into() })])),
        ("object", b"{}", b"", Err(ParseError { why: "ruff printed no JSON findings: {}".into() })),
        ("missing filename", br#"[
            {"code":"F401","filename":"a.py","location":{"row":1,"column":8},"message":"unused"},
            {"code":"F401","location":{"row":2,"column":8},"message":"unused"}
        ]"#, b"bad diagnostic", Err(ParseError { why: "ruff printed no JSON findings: bad diagnostic".into() })),
        ("invalid", b"garbage", b"ruff failed: invalid --select", Err(ParseError { why: "ruff printed no JSON findings: ruff failed: invalid --select".into() })),
    ];
    let mut failed = Vec::new();
    for (name, stdout, stderr, want) in rows {
        let out = Output { code: Some(1), stdout: stdout.to_vec(), stderr: stderr.to_vec() };
        let got = coded_hits(&out, Path::new("/work/project/cap-ruff"), Path::new("/work/project/cap-ruff"));
        if got != want { failed.push((name, got)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
