use super::{detekt_refusal, parse_detekt, run_detekt, unknown_rule};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static DETEKT: Entry = Entry {
    name: "detekt",
    engine: Engine::Detekt,
    program: "detekt",
    needs: &["detekt"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["1.23"],
    since: &[],
    refuse: detekt_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_rule,
    read: parse_detekt,
    run: run_detekt,
};
