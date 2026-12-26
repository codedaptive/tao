use super::{parse_periphery, periphery_refusal, run_periphery};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use rules::Engine;

pub static PERIPHERY: Entry = Entry {
    name: "periphery",
    engine: Engine::Periphery,
    program: "periphery",
    needs: &["periphery"],
    never: None,
    args: &["scan", "--skip-build", "--format", "json", "--disable-update-check", "--quiet"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["version"], read: version_word, wrap: None }),
    lines: &["3.8"],
    since: &[
        Since { what: "superfluousIgnoreCommand", version: "3.5.0", uses: Uses::Check("superfluousIgnoreCommand") },
        Since { what: "redundantPublicAccessibility", version: "2.5.0", uses: Uses::Check("redundantPublicAccessibility") },
        Since { what: "redundantProtocol", version: "2.3.0", uses: Uses::Check("redundantProtocol") },
        Since { what: "--skip-build", version: "2.0.0", uses: Uses::Every },
        Since { what: "Swift Package Manager support", version: "2.0.0", uses: Uses::Every },
    ],
    refuse: periphery_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_periphery,
    run: run_periphery,
};
