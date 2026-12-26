use super::{run_swift_package, swift_version};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use crate::layers::{layers_refusal, read_layers};
use crate::types::ParseError;
use rules::Engine;

pub static SWIFT_PACKAGE: Entry = Entry {
    name: "swift-package",
    engine: Engine::SwiftPackage,
    program: "swift",
    needs: &["swift"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: |_, p| read_layers(p).map(drop) },
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: swift_version, wrap: None }),
    lines: &["6.4"],
    since: &[],
    refuse: |check| layers_refusal("swift-package", check),
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: |_, _, _, _| {
        Err(ParseError { why: "swift output is never read by the entry: the swift-package flow reads SwiftPM's answer".to_string() })
    },
    run: run_swift_package,
};
