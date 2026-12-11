use super::{parse_sqlfluff, run_sqlfluff, sqlfluff_refusal, unknown_rule};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

pub static SQLFLUFF: Entry = Entry {
    name: "sqlfluff",
    engine: Engine::Sqlfluff,
    program: "sqlfluff",
    needs: &["sqlfluff"],
    never: None,
    args: &[
        "lint",
        "--format",
        "json",
        "--nocolor",
        "--disable-progress-bar",
        "--disable-noqa",
        "--disregard-sqlfluffignores",
        "--exclude-rules=",
        "--ignore=",
    ],
    pick: Pick::Arg("--rules="),
    params: Params::Args(&[]),
    config: Some("--config="),
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["4.5"],
    since: &[],
    refuse: sqlfluff_refusal,
    unknown: unknown_rule,
    read: parse_sqlfluff,
    run: run_sqlfluff,
};
