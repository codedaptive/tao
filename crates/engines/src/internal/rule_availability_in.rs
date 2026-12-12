use crate::rule_availability_with::rule_availability_with;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::types::Availability;
use rules::Rule;
use std::cell::Cell;
use std::path::Path;

pub fn rule_availability_in(rule: &Rule, folder: &Path) -> Availability {
    rule_availability_with(rule, folder, &check_host(None, &Cell::new(None), &Default::default()), probed_version)
}
