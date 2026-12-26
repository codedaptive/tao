use super::{cargo_audit_refusal, parse_cargo_audit, run_cargo_audit};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;

pub static CARGO_AUDIT: Entry = Entry {
    name: "cargo-audit",
    engine: Engine::CargoAudit,
    program: "cargo-audit",
    needs: &["cargo-audit"],
    never: None,
    args: &["audit", "--no-fetch", "--no-yanked", "--json"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["0.23"],
    since: &[],
    refuse: cargo_audit_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_cargo_audit,
    run: run_cargo_audit,
};
