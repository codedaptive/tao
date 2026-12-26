use super::{parse_pylint, pylint_refusal, unknown_message};
use crate::entry::{run_plain, version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static PYLINT: Entry = Entry {
    name: "pylint",
    engine: Engine::Pylint,
    program: "pylint",
    needs: &["pylint"],
    never: None,
    args: &[
        "--persistent=n",
        "--output-format=json2",
        "--disable=all",
        "--enable=unknown-option-value,useless-option-value",
        "--ignore=CVS",
        "--ignore-patterns=^\\.#",
        "--ignore-paths=",
    ],
    pick: Pick::Arg("--enable="),
    params: Params::Args(&[]),
    config: Some("--rcfile="),
    rule_config: RuleConfig::Taken,
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &[] },
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["4.1"],
    since: &[],
    refuse: pylint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_message,
    read: parse_pylint,
    run: run_plain,
};
