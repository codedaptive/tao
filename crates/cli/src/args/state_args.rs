//! `StateArgs`: what `cctao state` is asked to do.

/// `cctao state [--json]` shows what cctao keeps under the home folder (`Show`, `json` for one JSON object);
/// `cctao state off` and `cctao state on` set recording in the config file (`Set`, `on` for `on`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateArgs {
    Show { json: bool },
    Set { on: bool },
}
