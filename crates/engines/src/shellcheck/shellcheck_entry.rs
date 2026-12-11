use super::{parse_shellcheck, run_shellcheck, shellcheck_refusal, shellcheck_version};
use crate::entry::{Entry, Narrow, Params, Pick, Since, Uses, VersionProbe};
use rules::Engine;

pub static SHELLCHECK: Entry = Entry {
    name: "shellcheck",
    engine: Engine::ShellCheck,
    program: "shellcheck",
    needs: &["shellcheck"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: Some("--rcfile="),
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: shellcheck_version, wrap: None }),
    lines: &["0.11"],
    since: &[
        Since { what: "-f json1", version: "0.7.0", uses: Uses::Every },
        Since { what: "--rcfile", version: "0.10.0", uses: Uses::Config },
    ],
    refuse: shellcheck_refusal,
    unknown: |_, _| None,
    read: parse_shellcheck,
    run: run_shellcheck,
};
