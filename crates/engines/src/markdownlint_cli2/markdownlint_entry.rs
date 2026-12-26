use super::{markdownlint_refusal, markdownlint_version, parse_markdownlint, run_markdownlint};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static MARKDOWNLINT: Entry = Entry {
    name: "markdownlint",
    engine: Engine::Markdownlint,
    program: "markdownlint-cli2",
    needs: &["markdownlint-cli2", "node"],
    never: None,
    args: &["--no-globs"],
    pick: Pick::File("--config"),
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--help"], read: markdownlint_version, wrap: None }),
    lines: &["0.24"],
    since: super::markdownlint_since::MARKDOWNLINT_SINCE,
    refuse: markdownlint_refusal,
    rule_alias: |check| super::md_rule_of(check).map(|rule| rule.names[0].to_string()),
    unknown: |_, _| None,
    read: parse_markdownlint,
    run: run_markdownlint,
};
