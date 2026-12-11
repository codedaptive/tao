use super::run_cargo_metadata;
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use crate::layers::{layers_refusal, read_layers};
use crate::types::ParseError;
use rules::Engine;

pub static CARGO_METADATA: Entry = Entry {
    name: "cargo-metadata",
    engine: Engine::CargoMetadata,
    program: "cargo",
    needs: &["cargo"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: |_, p| read_layers(p).map(drop) },
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["1.95"],
    since: &[],
    refuse: |check| layers_refusal("cargo-metadata", check),
    unknown: |_, _| None,
    read: |_, _, _, _| {
        Err(ParseError { why: "cargo output is never read by the entry: the cargo-metadata flow reads cargo's answer".to_string() })
    },
    run: run_cargo_metadata,
};
