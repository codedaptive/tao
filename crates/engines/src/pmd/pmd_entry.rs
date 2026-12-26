use super::{parse_pmd, pmd_refusal, pmd_version, run_pmd, unknown_ruleset};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

const NO_NOPMD: &str = "--suppress-marker=TM-NOPMD-OFF";

pub static PMD: Entry = Entry {
    name: "pmd",
    engine: Engine::Pmd,
    program: "pmd",
    needs: &["pmd"],
    never: None,
    args: &["check", "--no-cache", "--no-progress", "--format=sarif", NO_NOPMD],
    pick: Pick::Arg("--rulesets="),
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: pmd_version, wrap: None }),
    lines: &["7.29"],
    since: &[],
    refuse: pmd_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_ruleset,
    read: parse_pmd,
    run: run_pmd,
};
