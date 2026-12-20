// codechi:test zut
use super::messages;
use procio::Output;

#[test]
fn messages_preserves_lines_and_checks_blocking_errors() {
    let error = r#"{"file":"a.py","line":1,"column":0,"message":"bad type","severity":"error","code":"assignment"}"#;
    let syntax = r#"{"file":"a.py","line":2,"column":0,"message":"invalid","severity":"error","code":"syntax"}"#;
    let first = format!("{error}\n");
    let pair = format!("{first}{syntax}");
    for (code, stdout, expected) in [
        (0, pair.as_str(), Ok(vec![first.as_str(), syntax])),
        (0, "not JSON", Err("mypy printed no JSON findings: ")),
        (2, error, Err("mypy stopped at a blocking error")),
        (2, syntax, Ok(vec![syntax])),
    ] {
        let out = Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: Vec::new() };
        let result = messages(&out, stdout, &["syntax"]);
        match expected {
            Ok(lines) => assert_eq!(result.unwrap().into_iter().map(|(line, _)| line).collect::<Vec<_>>(), lines),
            Err(prefix) => assert!(result.is_err_and(|err| err.why.starts_with(prefix)), "{code}: {stdout}"),
        }
    }
}
