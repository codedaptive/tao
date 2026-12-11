//! `hits_tessera`: one `Engine::Tessera` rule, which is never run.

use super::tessera_entry::NO_ADAPTER;
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

/// Always `NotAvailable` with `NO_ADAPTER`: this build has no adapter for the graph engine, since Ting (`ccting`)
/// defines no finding record for cctao to read yet, so `ts` is neither run nor looked up. It is `TESSERA`'s flow, so
/// it takes the arguments every flow takes.
pub(crate) fn hits_tessera(_entry: &Entry, _rule: &Rule, _folder: &Path, _host: &Host) -> Result<Vec<Hit>, Stop> {
    Err(Stop::NotAvailable { why: NO_ADAPTER.to_string() })
}
