//! `TESSERA`: the graph engine (`Engine::Tessera`) as an entry, never available.

use super::hits_tessera;
use crate::entry::{Entry, Narrow, Params, Pick};
use crate::ParseError;
use rules::Engine;

const PREFIX: &str = "no adapter for ";
const NAME: &str = Engine::Tessera.name();
const SUFFIX: &str = " in this build";
const LEN: usize = PREFIX.len() + NAME.len() + SUFFIX.len();
const BYTES: [u8; LEN] = joined();

/// The why for every `Engine::Tessera` rule: `no adapter for <name> in this build`, with `Engine::Tessera.name()`.
/// Built at compile time because `Entry::never` is a `&'static str` and the text must follow `name()`.
pub(super) const NO_ADAPTER: &str = match core::str::from_utf8(&BYTES) {
    Ok(text) => text,
    Err(_) => panic!("NO_ADAPTER is not UTF-8"),
};

/// `PREFIX`, `NAME` and `SUFFIX`, one after the other.
const fn joined() -> [u8; LEN] {
    let mut out = [0u8; LEN];
    let parts = [PREFIX.as_bytes(), NAME.as_bytes(), SUFFIX.as_bytes()];
    let mut at = 0;
    let mut part = 0;
    while part < parts.len() {
        let mut i = 0;
        while i < parts[part].len() {
            out[at] = parts[part][i];
            at += 1;
            i += 1;
        }
        part += 1;
    }
    out
}

/// `ts slop --json` in the rule file's folder, which no rule runs: this build has no adapter for the graph engine,
/// since Ting (`ccting`) defines no finding record for cctao to read yet, so the entry is never available, nothing is
/// looked up or run, and its version is never read. Its reader is never reached and says so. It takes no params, so
/// a rule with one is refused before any flow (`refused`, through `param_args`) and is `Failed`.
pub static TESSERA: Entry = Entry {
    name: Engine::Tessera.name(),
    engine: Engine::Tessera,
    program: "ts",
    needs: &[],
    never: Some(NO_ADAPTER),
    args: &["slop", "--json"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: None,
    lines: &[],
    refuse: |_| None,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: format!("{} has no reader", Engine::Tessera.name()) }),
    run: hits_tessera,
};
