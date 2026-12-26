use super::{parse_phpstan, phpstan_refusal, run_phpstan, unknown_level};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static PHPSTAN: Entry = Entry {
    name: "phpstan",
    engine: Engine::Phpstan,
    program: "phpstan",
    needs: &["phpstan", "php"],
    never: None,
    args: &["analyse", "--no-progress", "--no-interaction", "--no-ansi", "--error-format=json"],
    pick: Pick::Arg("--level="),
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.3"],
    since: &[],
    refuse: phpstan_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_level,
    read: parse_phpstan,
    run: run_phpstan,
};
