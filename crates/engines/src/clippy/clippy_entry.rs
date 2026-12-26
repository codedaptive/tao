use super::{clippy_refusal, hits_clippy, parse_clippy};
use crate::entry::{version_word, Entry, Narrow, ParamArg, Params, Pick, Reach, RuleConfig, Since, Threshold, Uses, VersionProbe};
use rules::Engine;

pub static CLIPPY: Entry = Entry {
    name: "clippy",
    engine: Engine::Clippy,
    program: "cargo",
    needs: &["cargo-clippy", "clippy-driver"],
    never: None,
    args: &["clippy", "--all-targets", "--keep-going", "--message-format=json", "--quiet", "--"],
    pick: Pick::ArgBut { flag: "--force-warn=", but: "warnings", but_flag: "--warn=" },
    params: Params::Thresholds {
        args: &[ParamArg { name: "allow", flag: "--allow=" }],
        thresholds: &[Threshold {
            name: "max_nesting",
            check: "clippy::excessive_nesting",
            max: 1000,
            setting: |n| format!("excessive-nesting-threshold = {n}\n"),
        }],
        reach: Reach::Dir { env: "CLIPPY_CONF_DIR", file: "clippy.toml" },
    },
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["clippy", "--version"], read: version_word, wrap: None }),
    lines: &["0.1.95"],
    since: &[
        Since { what: "locate-project --workspace", version: "0.1.48", uses: Uses::Every },
        Since { what: "locate-project --message-format plain", version: "0.1.48", uses: Uses::Every },
    ],
    refuse: clippy_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_clippy,
    run: hits_clippy,
};
