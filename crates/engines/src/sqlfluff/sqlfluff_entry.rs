use super::{parse_sqlfluff, run_sqlfluff, sqlfluff_refusal, unknown_rule};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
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
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["4.5"],
    since: &[
        Since { what: "JSON start_line_no and start_line_pos", version: "3.0.0", uses: Uses::Every },
        Since { what: "--disable-noqa", version: "0.9.0", uses: Uses::Every },
        Since { what: "--config", version: "0.9.0", uses: Uses::Config },
        Since { what: "--disregard-sqlfluffignores", version: "0.4.0", uses: Uses::Every },
        Since { what: "--exclude-rules", version: "0.1.4", uses: Uses::Every },
        Since { what: "--rules", version: "0.0.7", uses: Uses::Every },
    ],
    refuse: sqlfluff_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_rule,
    read: parse_sqlfluff,
    run: run_sqlfluff,
};
