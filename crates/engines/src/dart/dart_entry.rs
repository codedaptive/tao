use super::{dart_refusal, parse_dart, run_dart};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static DART: Entry = Entry {
    name: "dart",
    engine: Engine::Dart,
    program: "dart",
    needs: &["dart"],
    never: None,
    args: &["--suppress-analytics", "analyze", "--format", "machine"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &[] },
    version: Some(VersionProbe { args: &["--suppress-analytics", "--version"], read: version_word, wrap: None }),
    lines: &["3.14"],
    since: &[],
    refuse: dart_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_dart,
    run: run_dart,
};
