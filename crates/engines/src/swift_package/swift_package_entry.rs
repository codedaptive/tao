//! `SWIFT_PACKAGE`: SwiftPM's dump-package as an entry, reading the layer direction of Swift packages.

use super::{run_swift_package, swift_version};
use crate::entry::{Entry, Narrow, Params, Pick, VersionProbe};
use crate::layers::{layers_refusal, read_layers};
use crate::types::ParseError;
use rules::Engine;

/// swift run by its own flow, `run_swift_package`, for the one check `layers` (any other is refused before anything
/// runs, `layers_refusal`). The command is `swift package --scratch-path <scratch>/build dump-package`
/// (`dump_package_cmd`), run in each package's folder once for each Package.swift in the rule's files: the same read
/// as `swift package dump-package --package-path <folder>`, with anything SwiftPM writes kept in a scratch folder
/// rather than the package's `.build`. Each `fileSystem` dependency (`local` in older Swift) is a path dependency
/// (`local_dependencies`); one that points to a later layer than its package's is a finding (`layer_hits`). Swift
/// runs the manifest to answer, as `swift build` does; dump-package resolves no dependency, so nothing is fetched.
///
/// The params, read by `read_layers` and refused before anything runs when missing or bad: `layers` and `place`. A
/// rule runs alone (`shares_with`), and no check run is counted, so its `raw_chars` is `None`: no agent reads
/// SwiftPM's JSON, and counting it would inflate the savings. The flow reads SwiftPM's answer itself, so `read` only
/// says so; `args`, `after` and `config` are not used. swift never says it does not know a check, so `unknown` gives
/// `None`. The version is the word after `Swift version` in `swift --version` (`swift_version`).
pub static SWIFT_PACKAGE: Entry = Entry {
    name: "swift-package",
    engine: Engine::SwiftPackage,
    program: "swift",
    needs: &["swift"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: |_, p| read_layers(p).map(drop) },
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: swift_version, wrap: None }),
    lines: &["6.4"],
    refuse: |check| layers_refusal("swift-package", check),
    unknown: |_, _| None,
    read: |_, _, _, _| {
        Err(ParseError { why: "swift output is never read by the entry: the swift-package flow reads SwiftPM's answer".to_string() })
    },
    run: run_swift_package,
};
