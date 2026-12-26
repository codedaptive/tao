use super::{mypy_refusal, parse_mypy, run_mypy, unknown_code};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use crate::null_device::null_device;
use rules::Engine;

pub static MYPY: Entry = Entry {
    name: "mypy",
    engine: Engine::Mypy,
    program: "mypy",
    needs: &["mypy"],
    never: None,
    args: &["--output=json", concat!("--cache-dir=", null_device!())],
    pick: Pick::Arg("--enable-error-code="),
    params: Params::Args(&[]),
    config: Some("--config-file="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.4"],
    since: &[Since { what: "--output=json", version: "1.11", uses: Uses::Every }],
    refuse: mypy_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_code,
    read: parse_mypy,
    run: run_mypy,
};
