// codechi:test zut
use super::{kind_of, CheckKind};
use crate::types::Stop;
use procio::Output;

#[test]
fn kind_of_cases() {
    let unknown = Err(Stop::UnknownCheck { said: "'no_such_code_xyz' isn't a recognized diagnostic code.".into() });
    let failed_stop = Err(Stop::Failed { code: Some(64), stderr: "dart's probe of `x` failed: Could not find a command named \"analyze\".\n".into() });
    let rows: [(&str, Option<i32>, &str, &str, &str, Result<CheckKind, Stop>); 6] = [
        ("short and unrelated", Some(2), "W|X|UNDEFINED_LINT\nW|X|OTHER|a|1|2|3|msg", "", "x", Ok(CheckKind::Lint)),
        ("unknown code", Some(2), include_str!("fixtures/probe_unknown.txt"), "", "no_such_code_xyz", unknown),
        ("lint", Some(0), include_str!("fixtures/probe_lint.txt"), "", "prefer_single_quotes", Ok(CheckKind::Lint)),
        ("diagnostic", Some(2), include_str!("fixtures/probe_diagnostic.txt"), "", "unused_local_variable",
            Ok(CheckKind::Diagnostic)),
        ("other exit", Some(64), "", "Could not find a command named \"analyze\".\n", "x", failed_stop),
        ("killed", None, "", "", "x", Err(Stop::Failed { code: None, stderr: "dart's probe of `x` failed: ".into() })),
    ];
    let mut failed = Vec::new();
    for (name, code, stdout, stderr, check, want) in rows {
        let out = Output { code, stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() };
        let got = kind_of(&out, check);
        if got != want {
            eprintln!("{name}: got {got:?}");
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
