use super::{eslint_refusal, eslint_unknown, eslint_version, parse_eslint, run_eslint};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static ESLINT: Entry = Entry {
    name: "eslint",
    engine: Engine::Eslint,
    program: "eslint",
    needs: &["eslint", "node"],
    never: None,
    args: &[
        "--format",
        "json",
        "--no-inline-config",
        "--no-ignore",
        "--pass-on-unpruned-suppressions",
        "--no-error-on-unmatched-pattern",
    ],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &[] },
    version: Some(VersionProbe { args: &["--version"], read: eslint_version, wrap: None }),
    lines: &["10.15"],
    since: &[],
    refuse: eslint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: eslint_unknown,
    read: parse_eslint,
    run: run_eslint,
};
