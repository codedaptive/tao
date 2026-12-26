use super::{hadolint_refusal, parse_hadolint, run_hadolint};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static HADOLINT: Entry = Entry {
    name: "hadolint",
    engine: Engine::Hadolint,
    program: "hadolint",
    needs: &["hadolint"],
    never: None,
    args: &["--no-color", "-f", "sarif", "--disable-ignore-pragma"],
    pick: Pick::Arg("--error="),
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.15"],
    since: &[],
    refuse: hadolint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_hadolint,
    run: run_hadolint,
};
