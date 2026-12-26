use super::{parse_stylelint, run_stylelint, stylelint_refusal, stylelint_unknown};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use crate::null_device::null_device;
use rules::Engine;

pub static STYLELINT: Entry = Entry {
    name: "stylelint",
    engine: Engine::Stylelint,
    program: "stylelint",
    needs: &["stylelint", "node"],
    never: None,
    args: &[
        "--formatter",
        "json",
        "--ignore-disables",
        concat!("--ignore-path=", null_device!()),
        "--disable-default-ignores",
        "--allow-empty-input",
        "--no-cache",
    ],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["18.1"],
    since: &[],
    refuse: stylelint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: stylelint_unknown,
    read: parse_stylelint,
    run: run_stylelint,
};
