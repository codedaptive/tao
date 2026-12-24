// codechi:test zut
use super::messages;
use procio::Output;

#[test]
fn messages_preserves_lines_and_checks_blocking_errors() {
    let error = r#"{"file":"a.py","line":1,"column":0,"message":"bad type","severity":"error","code":"assignment"}"#;
    let syntax = r#"{"file":"a.py","line":2,"column":0,"message":"invalid","severity":"error","code":"syntax"}"#;
    let first = format!("{error}\n");
    let pair = format!("{first}{syntax}");
    let mixed = format!("{syntax}\n{error}");
    let spaced = format!("\n{first} \t\n{syntax}");
    let checks: &[&str] = &["syntax"];
    for (code, printed, stdout, requested, expected) in [
        (0, pair.as_str(), pair.as_str(), checks, Ok(vec![first.as_str(), syntax])),
        (0, spaced.as_str(), spaced.as_str(), checks, Ok(vec![first.as_str(), syntax])),
        (0, "not JSON", "not JSON", checks, Err("mypy printed no JSON findings: ")),
        (2, error, error, checks, Err("mypy stopped at a blocking error")),
        (2, syntax, syntax, checks, Ok(vec![syntax])),
        (2, mixed.as_str(), mixed.as_str(), checks, Err("mypy stopped at a blocking error")),
        (2, error, "", &[], Ok(vec![])),
        (2, error, error, &[], Ok(vec![error])),
        (2, error, "not JSON", &[], Err("mypy printed no JSON findings: ")),
    ] {
        let out = Output { code: Some(code), stdout: printed.as_bytes().to_vec(), stderr: Vec::new() };
        let result = messages(&out, stdout, requested);
        match expected {
            Ok(lines) => assert_eq!(result.unwrap().into_iter().map(|(line, _)| line).collect::<Vec<_>>(), lines),
            Err(prefix) => assert!(result.is_err_and(|err| err.why.starts_with(prefix)), "{code}: {stdout}"),
        }
    }
}
