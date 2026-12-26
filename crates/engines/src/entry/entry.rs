use super::{Narrow, Params, Pick, ReadFn, RuleConfig, RunFn, Since, VersionProbe};
use ports::Output;
use rules::Engine;

#[derive(Debug)]
pub struct Entry {
    pub name: &'static str,
    pub engine: Engine,
    pub program: &'static str,
    pub needs: &'static [&'static str],
    pub never: Option<&'static str>,
    pub args: &'static [&'static str],
    pub pick: Pick,
    pub params: Params,
    pub config: Option<&'static str>,
    pub rule_config: RuleConfig,
    pub after: &'static [&'static str],
    pub narrow: Narrow,
    pub version: Option<VersionProbe>,
    pub lines: &'static [&'static str],
    pub since: &'static [Since],
    pub refuse: fn(&str) -> Option<String>,
    pub rule_alias: fn(&str) -> Option<String>,
    pub unknown: fn(&Output, &str) -> Option<String>,
    pub read: ReadFn,
    pub(crate) run: RunFn,
}
