use super::{parse_swiftlint, run_swiftlint, swiftlint_refusal, unknown_rule};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, Reach, RuleConfig, Since, Threshold, Uses, VersionProbe};
use rules::Engine;

pub static SWIFTLINT: Entry = Entry {
    name: "swiftlint",
    engine: Engine::SwiftLint,
    program: "swiftlint",
    needs: &["swiftlint"],
    never: None,
    args: &["lint", "--reporter", "json", "--quiet"],
    pick: Pick::Arg("--only-rule="),
    params: Params::Thresholds {
        args: &[],
        thresholds: &[
            Threshold {
                name: "max_complexity",
                check: "cyclomatic_complexity",
                max: 1000,
                setting: |n| format!("cyclomatic_complexity:\n  warning: {n}\n  error: {n}\n"),
            },
            Threshold {
                name: "max_lines",
                check: "file_length",
                max: 100000,
                setting: |n| format!("file_length:\n  warning: {n}\n  error: {n}\n"),
            },
        ],
        reach: Reach::File { option: "--config=", ext: "yml", own: Some(".swiftlint.yml") },
    },
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["version"], read: version_word, wrap: None }),
    lines: &["0.65"],
    since: &[
        Since { what: "--only-rule", version: "0.56.0", uses: Uses::Every },
        Since { what: "--reporter json", version: "0.9.0", uses: Uses::Every },
        Since { what: "--quiet", version: "0.9.0", uses: Uses::Every },
        Since { what: "cyclomatic_complexity", version: "0.7.0", uses: Uses::Param("max_complexity") },
        Since { what: "--config", version: "0.2.0", uses: Uses::Param("max_complexity") },
        Since { what: "--config", version: "0.2.0", uses: Uses::Param("max_lines") },
        Since { what: "--config", version: "0.2.0", uses: Uses::Config },
    ],
    refuse: swiftlint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_rule,
    read: parse_swiftlint,
    run: run_swiftlint,
};
