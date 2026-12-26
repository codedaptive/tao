use super::{no_such_rule, parse_yamllint, run_yamllint, yamllint_refusal};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static YAMLLINT: Entry = Entry {
    name: "yamllint",
    engine: Engine::Yamllint,
    program: "yamllint",
    needs: &["yamllint"],
    never: None,
    args: &["-f", "parsable"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["1.38"],
    since: &[],
    refuse: yamllint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: no_such_rule,
    read: parse_yamllint,
    run: run_yamllint,
};
