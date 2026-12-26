use super::{parse_ruff, ruff_refusal, ruff_unmerged, unknown_selector};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, Reach, RuleConfig, Threshold, VersionProbe};
use rules::Engine;

pub static RUFF: Entry = Entry {
    name: "ruff",
    engine: Engine::Ruff,
    program: "ruff",
    needs: &["ruff"],
    never: None,
    args: &["check", "--no-cache", "--output-format", "json", "--ignore-noqa"],
    pick: Pick::Arg("--select="),
    params: Params::Thresholds {
        args: &[],
        thresholds: &[Threshold {
            name: "max_complexity",
            check: "C901",
            max: 1000,
            setting: |n| format!("lint.mccabe.max-complexity={n}"),
        }],
        reach: Reach::Arg("--config="),
    },
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &["--force-exclude"] },
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["0.17"],
    since: &[],
    refuse: ruff_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_selector,
    read: parse_ruff,
    run: ruff_unmerged,
};
