use super::{parse_vulture, run_vulture, vulture_refusal};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use crate::null_device::null_device;
use rules::Engine;

pub static VULTURE: Entry = Entry {
    name: "vulture",
    engine: Engine::Vulture,
    program: "vulture",
    needs: &["vulture"],
    never: None,
    args: &[concat!("--config=", null_device!())],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &["."],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.16"],
    since: &[
        Since { what: "--config", version: "2.12", uses: Uses::Every },
        Since { what: "exit code 3 for dead code", version: "2.9", uses: Uses::Every },
        Since { what: "V105", version: "1.6", uses: Uses::Check("V105") },
        Since { what: "V201", version: "0.22", uses: Uses::Check("V201") },
        Since { what: "V102", version: "0.16", uses: Uses::Check("V102") },
        Since { what: "--version", version: "0.15", uses: Uses::Every },
        Since { what: "V104", version: "0.12", uses: Uses::Check("V104") },
        Since { what: "V101", version: "0.3", uses: Uses::Check("V101") },
    ],
    refuse: vulture_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_vulture,
    run: run_vulture,
};
