use super::{parse_periphery, periphery_refusal, run_periphery};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

pub static PERIPHERY: Entry = Entry {
    name: "periphery",
    engine: Engine::Periphery,
    program: "periphery",
    needs: &["periphery"],
    never: None,
    args: &["scan", "--skip-build", "--format", "json", "--disable-update-check", "--quiet"],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["version"], read: version_word, wrap: None }),
    lines: &["3.8"],
    since: &[],
    refuse: periphery_refusal,
    unknown: |_, _| None,
    read: parse_periphery,
    run: run_periphery,
};
