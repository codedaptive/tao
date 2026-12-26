use super::hits_tessera;
use super::no_adapter::NO_ADAPTER;
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig};
use crate::ParseError;
use rules::Engine;

pub static TESSERA: Entry = Entry {
    name: Engine::Tessera.name(),
    engine: Engine::Tessera,
    program: "ts",
    needs: &[],
    never: Some(NO_ADAPTER),
    args: &["slop", "--json"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Cannot,
    version: None,
    lines: &[],
    since: &[],
    refuse: |_| None,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: format!("{} has no reader", Engine::Tessera.name()) }),
    run: hits_tessera,
};
