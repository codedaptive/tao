//! `SHELLCHECK`: the shellcheck engine as an entry.

use super::{parse_shellcheck, run_shellcheck, shellcheck_refusal, shellcheck_version};
use crate::entry::{Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

/// shellcheck run by its own flow, `run_shellcheck`: it lists the scripts and builds its command with
/// `shellcheck_cmd`, which reads none of `args`, `after` or `config`; `entry_cmd` is not used. The check is never passed (`Pick::None`): every check runs (`--enable=all`) and the reader
/// (`parse_shellcheck`) keeps the rule's code. A malformed code is refused before anything runs
/// (`shellcheck_refusal`). shellcheck never says it does not know a code, so `unknown` gives `None`; a well-formed
/// code not on cctao's list (`shellcheck_codes.txt`) is not available through the run instead. A shellcheck rule
/// takes no params.
///
/// Not narrowed (`Narrow::Cannot`): shellcheck follows a sourced script only when that script is given too, so a list
/// cut to the paths adds SC1091 and SC2154 to a file that sources one left out. It runs over the rule's scripts, its
/// findings cut to the paths afterwards.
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
    refuse: shellcheck_refusal,
    unknown: |_, _| None,
    read: parse_shellcheck,
    run: run_shellcheck,
};
