use super::shellcheck_since::SHELLCHECK_SINCE;
use super::{parse_shellcheck, run_shellcheck, shellcheck_refusal, shellcheck_version};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static SHELLCHECK: Entry = Entry {
    name: "shellcheck",
    engine: Engine::ShellCheck,
    program: "shellcheck",
    needs: &["shellcheck"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: Some("--rcfile="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: shellcheck_version, wrap: None }),
    lines: &["0.11"],
    since: SHELLCHECK_SINCE,
    refuse: shellcheck_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_shellcheck,
    run: run_shellcheck,
};
