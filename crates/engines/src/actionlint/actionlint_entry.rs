use super::{actionlint_refusal, parse_actionlint, run_actionlint, unknown_kind};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use rules::Engine;

const TEMPLATE: &str = r#"{"kinds":{{json allKinds}},"errors":{{json .}}}"#;

pub static ACTIONLINT: Entry = Entry {
    name: "actionlint",
    engine: Engine::Actionlint,
    program: "actionlint",
    needs: &["actionlint"],
    never: None,
    args: &["-no-color", "-format", TEMPLATE],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["-version"], read: version_word, wrap: None }),
    lines: &["1.7"],
    since: &[
        Since { what: "allKinds", version: "1.6.26", uses: Uses::Every },
        Since { what: "-format", version: "1.6.0", uses: Uses::Every },
        Since { what: "json template function", version: "1.6.0", uses: Uses::Every },
        Since { what: "pyflakes integration", version: "1.2.0", uses: Uses::Check("pyflakes") },
        Since { what: "shellcheck integration", version: "1.0.0", uses: Uses::Check("shellcheck") },
    ],
    refuse: actionlint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_kind,
    read: parse_actionlint,
    run: run_actionlint,
};
