use super::{gitleaks_refusal, parse_gitleaks, run_gitleaks, unknown_rule_id};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use rules::Engine;

pub static GITLEAKS: Entry = Entry {
    name: "gitleaks",
    engine: Engine::Gitleaks,
    program: "gitleaks",
    needs: &["gitleaks"],
    never: None,
    args: &["dir", "--no-banner", "--no-color", "--redact", "--ignore-gitleaks-allow", "--report-format=sarif", "--report-path=-"],
    pick: Pick::Arg("--enable-rule="),
    params: Params::Args(&[]),
    config: Some("--config="),
    rule_config: RuleConfig::Taken,
    after: &["."],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["version"], read: version_word, wrap: None }),
    lines: &["8.30"],
    since: &[Since { what: "dir", version: "8.19.0", uses: Uses::Every }],
    refuse: gitleaks_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_rule_id,
    read: parse_gitleaks,
    run: run_gitleaks,
};
