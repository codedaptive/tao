// codechi:test zit
//! Unit tests for parse_user_config: the two keys, `savings_line` None and `state` true when absent, and one-line errors.

use super::{parse_user_config, UserConfig};

#[test]
fn parse_user_config_reads_savings_line_and_state() {
    let config = |savings_line, state| Ok(UserConfig { savings_line, state });
    let cases: [(&str, &str, Result<UserConfig, String>); 14] = [
        ("empty", "", config(None, true)),
        ("comment only", "# c\n", config(None, true)),
        ("savings_line false", "savings_line = false", config(Some(false), true)),
        ("savings_line true", "savings_line = true", config(Some(true), true)),
        ("state false", "state = false\n", config(None, false)),
        ("both", "savings_line = false\nstate = false\n", config(Some(false), false)),
        ("savings_line not bool", "savings_line = 0", Err("savings_line must be true or false".into())),
        ("state not bool", "state = \"off\"", Err("state must be true or false".into())),
        ("unknown key", "colour = 1", Err("unknown key `colour`".into())),
        ("unknown beside a valid key", "savings_line = false\nx = 1", Err("unknown key `x`".into())),
        ("unknown beside state", "state = true\nx = 1", Err("unknown key `x`".into())),
        ("first unknown in sorted order", "z = 1\na = 2", Err("unknown key `a`".into())),
        ("state table is not a bool", "[state]\nx = 1", Err("state must be true or false".into())),
        ("newline in key escaped", "\"a\\nb\" = 1", Err("unknown key `a\\nb`".into())),
    ];
    for (name, text, expected) in cases {
        assert_eq!(parse_user_config(text), expected, "{name}");
    }
    let why = parse_user_config("savings_line = ").unwrap_err();
    assert!(!why.is_empty() && !why.contains('\n'), "not TOML: {why:?}");
}
