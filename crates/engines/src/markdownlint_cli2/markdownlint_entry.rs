//! `MARKDOWNLINT`: the markdownlint engine (markdownlint-cli2) as an entry.

use super::{markdownlint_refusal, markdownlint_version, parse_markdownlint, run_markdownlint};
use crate::entry::{Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

pub static MARKDOWNLINT: Entry = Entry {
    name: "markdownlint",
    engine: Engine::Markdownlint,
    program: "markdownlint-cli2",
    needs: &["markdownlint-cli2", "node"],
    never: None,
    args: &["--no-globs"],
    pick: Pick::File("--config"),
    params: Params::Args(&[]),
    config: None,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["--help"], read: markdownlint_version, wrap: None }),
    lines: &["0.24"],
    refuse: markdownlint_refusal,
    unknown: |_, _| None,
    read: parse_markdownlint,
    run: run_markdownlint,
};
