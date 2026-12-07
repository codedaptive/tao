//! `CARGO_METADATA`: cargo metadata as an entry, reading the layer direction of a Cargo workspace.

use super::run_cargo_metadata;
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use crate::layers::{layers_refusal, read_layers};
use crate::types::ParseError;
use rules::Engine;

/// cargo run by its own flow, `run_cargo_metadata`, for the one check `layers` (any other is refused before anything
/// runs, `layers_refusal`). The command is `cargo_metadata_cmd`'s
/// `cargo metadata --no-deps --format-version 1 --offline --manifest-path <Cargo.toml>`, run in the rule file's
/// folder once for each Cargo.toml in the rule's files that no earlier answer covered: a workspace's answer covers
/// every member. A path dependency is a dependency entry that carries `path`, of every kind (normal, dev, build) and
/// target; one that points to a later layer than its package's is a finding (`layer_hits`). cargo never fetches:
/// `--offline` forbids it and `--no-deps` lists only the workspace's own packages.
///
/// The params, read by `read_layers` and refused before anything runs when missing or bad: `layers` and `place`. A
/// rule runs alone (`shares_with`), and no check run is counted, so its `raw_chars` is `None`: no agent reads cargo's
/// JSON, and counting it would inflate the savings. The flow reads cargo's answer itself, so `read` only says so;
/// `args`, `after` and `config` are not used. cargo never says it does not know a check, so `unknown` gives `None`.
/// The version is the first version word of `cargo --version`.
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
    refuse: |check| layers_refusal("cargo-metadata", check),
    unknown: |_, _| None,
    read: |_, _, _, _| {
        Err(ParseError { why: "cargo output is never read by the entry: the cargo-metadata flow reads cargo's answer".to_string() })
    },
    run: run_cargo_metadata,
};
