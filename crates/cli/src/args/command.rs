//! `Command`: what a cctao command line asks for.

use super::{BaselineArgs, CheckArgs, InstallArgs, RulesArgs, StateArgs};

/// The command parsed from cctao's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Check(CheckArgs),
    Rules(RulesArgs),
    Baseline(BaselineArgs),
    Install(InstallArgs),
    Uninstall,
    State(StateArgs),
    Help,
    Version,
}
