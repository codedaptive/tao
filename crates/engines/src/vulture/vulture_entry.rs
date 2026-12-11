use super::{parse_vulture, run_vulture, vulture_refusal};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use crate::null_device::null_device;
use rules::Engine;

pub static VULTURE: Entry = Entry {
    name: "vulture",
    engine: Engine::Vulture,
    program: "vulture",
    needs: &["vulture"],
    never: None,
    args: &[concat!("--config=", null_device!())],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    after: &["."],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.16"],
    since: &[],
    refuse: vulture_refusal,
    unknown: |_, _| None,
    read: parse_vulture,
    run: run_vulture,
};
