use super::{BaselineArgs, CheckArgs, ImportArgs, InstallArgs, RulesArgs, StateArgs, StatsArgs};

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
    HelpFor(&'static str),
    Version,
}
