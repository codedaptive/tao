use super::{clang_tidy_refusal, clang_tidy_version, parse_clang_tidy, run_clang_tidy, unknown_check};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static CLANG_TIDY: Entry = Entry {
    name: "clang-tidy",
    engine: Engine::ClangTidy,
    program: "clang-tidy",
    needs: &["clang-tidy"],
    never: None,
    args: &["--quiet", "--warnings-as-errors=-*"],
    pick: Pick::Arg("--checks=-*,"),
    params: Params::Args(&[]),
    config: Some("--config-file="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: clang_tidy_version, wrap: None }),
    lines: &["23.1"],
    since: &[],
    refuse: clang_tidy_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_check,
    read: parse_clang_tidy,
    run: run_clang_tidy,
};
