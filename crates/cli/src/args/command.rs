//! `Command`: what a cctao command line asks for.

use super::{BaselineArgs, CheckArgs, ImportArgs, InstallArgs, RulesArgs, StateArgs, StatsArgs};

/// The command parsed from cctao's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Check(CheckArgs),
    Rules(RulesArgs),
    Baseline(BaselineArgs),
    Install(InstallArgs),
    Uninstall,
    State(StateArgs),
    Stats(StatsArgs),
    Import(ImportArgs),
    Help,
    Version,
}
