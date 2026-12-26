use super::{parse_ripgrep, ripgrep_params, run_ripgrep};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use rules::Engine;

pub static RIPGREP: Entry = Entry {
    name: "ripgrep",
    engine: Engine::Ripgrep,
    program: "rg",
    needs: &["rg"],
    never: None,
    args: &["--json", "--no-config"],
    pick: Pick::None,
    params: Params::Flow { check: ripgrep_params },
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["15.2"],
    since: &[
        Since { what: "--json", version: "0.10.0", uses: Uses::Every },
        Since { what: "--no-config", version: "0.8.0", uses: Uses::Every },
    ],
    refuse: |_| None,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_ripgrep,
    run: run_ripgrep,
};
