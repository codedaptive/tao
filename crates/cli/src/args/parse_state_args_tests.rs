// codechi:test zit
//! Unit tests for parse_state_args.rs: each form `cctao state` takes, and the usage errors for what it does not.

use super::parse_state_args::parse_state_args;
use super::{StateArgs, UsageError};

const FIX: &str = "Run cctao state, cctao state --json, cctao state off or cctao state on.";

#[test]
fn parse_state_args_forms() {
    let error = |what: &str| Err(UsageError { what: what.to_string(), fix: FIX.to_string() });
    let rows: [(&[&str], Result<StateArgs, UsageError>); 9] = [
        (&[], Ok(StateArgs::Show { json: false })),
        (&["--json"], Ok(StateArgs::Show { json: true })),
        (&["off"], Ok(StateArgs::Set { on: false })),
        (&["on"], Ok(StateArgs::Set { on: true })),
        (&["of"], error("unknown argument 'of' for cctao state")),
        (&["--text"], error("unknown argument '--text' for cctao state")),
        (&["off", "--json"], error("unexpected argument '--json' after cctao state off")),
        (&["on", "off"], error("unexpected argument 'off' after cctao state on")),
        (&["--json", "--json"], error("unexpected argument '--json' after cctao state --json")),
    ];
    for (args, expected) in rows {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        assert_eq!(parse_state_args(&args), expected, "{args:?}");
    }
}
