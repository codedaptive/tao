use super::{parse_rubocop, rubocop_args, rubocop_refusal, run_rubocop, unrecognized_cop, with_rubocop_env};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static RUBOCOP: Entry = Entry {
    name: "rubocop",
    engine: Engine::Rubocop,
    program: "rubocop",
    needs: &["rubocop"],
    never: None,
    args: rubocop_args(cfg!(windows)),
    pick: Pick::Arg("--only="),
    params: Params::Args(&[]),
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &["--force-exclusion"] },
    version: Some(VersionProbe {
        args: &["--force-default-config", "--version"],
        read: version_word,
        wrap: Some(with_rubocop_env),
    }),
    lines: &["1.92"],
    since: &[],
    refuse: rubocop_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unrecognized_cop,
    read: parse_rubocop,
    run: run_rubocop,
};
