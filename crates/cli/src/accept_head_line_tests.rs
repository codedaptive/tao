// codechi:test rit
//! Unit tests for accept_head_line.rs: a read version shows its tested line or `untested`; an unread one shows its text.

use super::accept_head_line::accept_head_line;
use rules::Engine;

#[test]
fn accept_head_line_rows() {
    let cases = [
        ("ruff in line", Engine::Ruff, Ok("0.17.4"), "- ruff: 0.17.4 (tested line 0.17)"),
        ("git in line", Engine::Git, Ok("2.56.1"), "- git: 2.56.1 (tested line 2.56)"),
        ("ruff in no line", Engine::Ruff, Ok("0.18.0"), "- ruff: 0.18.0 (untested)"),
        ("not read", Engine::Ruff, Err("no version printed"), "- ruff: no version printed (untested)"),
        ("err text a version", Engine::Ruff, Err("0.17.4"), "- ruff: 0.17.4 (untested)"),
    ];
    let mut wrong = Vec::new();
    for (name, engine, version, expected) in cases {
        let got = accept_head_line(engine, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
