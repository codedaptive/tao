// codechi:test zut
use super::coded_hits;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics() {
    let rows: [(&str, &[u8], &[u8], Result<Vec<(String, Hit)>, ParseError>); 3] = [
        ("captured", include_bytes!("fixtures/e711_and_f401.json"), b"", Ok(vec![
            ("F401".into(), Hit { path: RelPath::new("example.py"), line: Some(1), col: Some(8), what: "`os` imported but unused".into() }),
            ("E711".into(), Hit { path: RelPath::new("example.py"), line: Some(3), col: Some(13), what: "Comparison to `None` should be `cond is None`".into() }),
        ])),
        ("null and outside", br#"[{"code":null,"filename":"/work/project/cap-ruff/a.py","location":{"row":1,"column":1},"message":"syntax"},{"code":"F401","filename":"/outside/a.py","location":{"row":1,"column":1},"message":"unused"}]"#, b"", Ok(vec![])),
        ("invalid", b"garbage", b"ruff failed: invalid --select", Err(ParseError { why: "ruff printed no JSON findings: ruff failed: invalid --select".into() })),
    ];
    for (name, stdout, stderr, want) in rows {
        let out = Output { code: Some(1), stdout: stdout.to_vec(), stderr: stderr.to_vec() };
        assert_eq!(coded_hits(&out, Path::new("/work/project/cap-ruff"), Path::new("/work/project/cap-ruff")), want, "{name}");
    }
}
