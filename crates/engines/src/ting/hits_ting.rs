use super::no_adapter::NO_ADAPTER;
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn hits_ting(_entry: &Entry, _rule: &Rule, _folder: &Path, _host: &Host) -> Result<Vec<Hit>, Stop> {
    Err(Stop::NotAvailable { why: NO_ADAPTER.to_string() })
}
