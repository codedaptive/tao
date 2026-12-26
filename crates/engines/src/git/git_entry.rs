use super::{git_params, git_refusal, run_git};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use crate::types::ParseError;
use rules::Engine;

pub static GIT: Entry = Entry {
    name: "git",
    engine: Engine::Git,
    program: "git",
    needs: &["git"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: git_params },
    config: None,
    rule_config: RuleConfig::Refused,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.56"],
    since: &[
        Since { what: "--inter-hunk-context", version: "1.6.2", uses: Uses::Every },
        Since { what: "--relative", version: "1.5.5", uses: Uses::Every },
        Since { what: "--src-prefix", version: "1.5.4", uses: Uses::Every },
        Since { what: "--dst-prefix", version: "1.5.4", uses: Uses::Every },
        Since { what: "--exclude-standard", version: "1.5.4", uses: Uses::Every },
        Since { what: "core.quotePath", version: "1.5.3", uses: Uses::Every },
    ],
    refuse: git_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: "git output is never read: the git entry's flow reads the change".to_string() }),
    run: run_git,
};
