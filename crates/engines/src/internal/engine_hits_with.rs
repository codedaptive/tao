//! `engine_hits_with`: one rule's hits from its engine's entry, once `flow_ready` says its flow may run.

use crate::entry_of::entry_of;
use crate::flow_ready::flow_ready;
use crate::host::Host;
use crate::types::{EngineVersion, Hit, Stop};
use rules::Rule;
use std::path::{Path, PathBuf};

/// The hits of `rule` under `folder`: the rule file's canonical folder, or the `Stop` its resolving gave. `flow_ready`
/// settles steps 1 to 5 (no file, base, not available, tested lines, list floor, unresolved folder; its doc gives
/// their order and departures) with `scripts` and `versions`; when it gives the folder, the engine entry's flow runs
/// the rule there through `host`.
pub(crate) fn engine_hits_with(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    versions: &[EngineVersion],
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
) -> Result<Vec<Hit>, Stop> {
    let folder = flow_ready(rule, folder, host, versions, scripts)?;
    let entry = entry_of(rule.engine);
    (entry.run)(entry, rule, folder, host)
}
