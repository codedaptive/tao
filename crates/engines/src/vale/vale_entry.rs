use super::{parse_vale, run_vale, vale_refusal, vale_unknown};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static VALE: Entry = Entry {
    name: "vale",
    engine: Engine::Vale,
    program: "vale",
    needs: &["vale"],
    never: None,
    args: &["--no-global", "--output=JSON"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["3.28"],
    since: &[],
    refuse: vale_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: vale_unknown,
    read: parse_vale,
    run: run_vale,
};
