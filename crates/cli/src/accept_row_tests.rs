// codechi:test rit
//! Unit tests for accept_row.rs: the `engine|lines|version|line` row for each kind of version cctao reports.

use super::accept_row::accept_row;
use rules::Engine;

#[test]
fn accept_row_rows() {
    let tessera_row = format!("{}||none|untested", Engine::Tessera.name());
    let cases = [
        ("in line", Engine::Ruff, Some(Ok("0.17.4")), "ruff|0.17|0.17.4|0.17"),
        ("in no line", Engine::Git, Some(Ok("2.55.0")), "git|2.56|2.55.0|untested"),
        ("not read", Engine::Ruff, Some(Err("no version printed")), "ruff|0.17|unreadable|untested"),
        ("not available", Engine::Ruff, None, "ruff|0.17|none|untested"),
        ("word with bar", Engine::Ruff, Some(Ok("0.17|4")), "ruff|0.17|unreadable|untested"),
        ("word with newline", Engine::Ruff, Some(Ok("0.17.4\n")), "ruff|0.17|unreadable|untested"),
        ("word with return", Engine::Ruff, Some(Ok("0.17.4\r")), "ruff|0.17|unreadable|untested"),
        ("no lines", Engine::Tessera, None, tessera_row.as_str()),
    ];
    let mut wrong = Vec::new();
    for (name, engine, version, expected) in cases {
        let got = accept_row(engine, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
