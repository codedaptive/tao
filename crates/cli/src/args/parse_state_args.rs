//! `parse_state_args`: the arguments after `cctao state`.

use super::{StateArgs, UsageError};

/// The forms `cctao state` takes, named in each of its usage errors.
const FIX: &str = "Run cctao state, cctao state --json, cctao state off or cctao state on.";

/// Nothing is `Show` as text, `--json` alone is `Show` as JSON, `off` alone and `on` alone are `Set`; an unknown first
/// argument, or any argument after the first (`off --json`, a second word), is a usage error naming it.
pub(super) fn parse_state_args(args: &[String]) -> Result<StateArgs, UsageError> {
    let Some((first, rest)) = args.split_first() else {
        return Ok(StateArgs::Show { json: false });
    };
    let parsed = match first.as_str() {
        "--json" => StateArgs::Show { json: true },
        "off" => StateArgs::Set { on: false },
        "on" => StateArgs::Set { on: true },
        other => {
            return Err(UsageError { what: format!("unknown argument '{other}' for cctao state"), fix: FIX.to_string() })
        }
    };
    match rest.first() {
        None => Ok(parsed),
        Some(extra) => Err(UsageError {
            what: format!("unexpected argument '{extra}' after cctao state {first}"),
            fix: FIX.to_string(),
        }),
    }
}
