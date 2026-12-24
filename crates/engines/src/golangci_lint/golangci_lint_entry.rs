use super::{golangci_lint_refusal, parse_golangci_lint, run_golangci_lint, unknown_linters};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, Since, Uses, VersionProbe};
use rules::Engine;

pub static GOLANGCI_LINT: Entry = Entry {
    name: "golangci-lint",
    engine: Engine::GolangciLint,
    program: "golangci-lint",
    needs: &["golangci-lint", "go"],
    never: None,
    args: &[
        "run",
        "--output.json.path=stdout",
        "--output.text.path=stderr",
        "--show-stats=false",
        "--issues-exit-code=1",
        "--max-issues-per-linter=0",
        "--max-same-issues=0",
        "--uniq-by-line=false",
        "--allow-parallel-runners",
        "--path-mode=abs",
        "--path-prefix=",
        "--fix=false",
    ],
    pick: Pick::Arg("--enable-only="),
    params: Params::Args(&[]),
    config: Some("--config="),
    after: &["./..."],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.15"],
    since: &[
        Since { what: "--path-mode=abs", version: "2.1.0", uses: Uses::Every },
        Since { what: "v2 output format configuration", version: "2.0.0", uses: Uses::Every },
    ],
    refuse: golangci_lint_refusal,
    rule_alias: crate::entry::no_alias,
    unknown: unknown_linters,
    read: parse_golangci_lint,
    run: run_golangci_lint,
};
