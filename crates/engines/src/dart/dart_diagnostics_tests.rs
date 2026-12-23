// codechi:test zut
use super::dart_diagnostics;
use procio::Output;

#[test]
fn dart_diagnostics_cases() {
    for (code, stdout, expected) in [
        (2, "INFO|LINT|X|a|1|2|3|m\r\n\nINFO|LINT|Y|b|4|5|6|n", Ok(vec![
            ("INFO|LINT|X|a|1|2|3|m\r\n", "X".to_string()),
            ("INFO|LINT|Y|b|4|5|6|n", "Y".to_string()),
        ])),
        (1, "bad", Err("dart analyze exited 1, not 0, 2 or 3: bad".to_string())),
        (0, "INFO|LINT|X|a|1|2|3|m\nbad\r\n", Err("dart analyze printed a line that is not a diagnostic: bad".to_string())),
    ] {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: Vec::new() };
        let got = dart_diagnostics(&out, stdout)
            .map(|rows| rows.into_iter().map(|(line, d)| (line, d.code)).collect::<Vec<_>>())
            .map_err(|e| e.why);
        assert_eq!(got, expected, "{stdout:?}");
    }
}
