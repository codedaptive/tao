use crate::availability_of::availability_of;
use crate::{Availability, EnginePorts};
use rules::Rule;
use std::path::Path;

pub fn rule_availability_in(rule: &Rule, folder: &Path, ports: EnginePorts<'_>) -> Availability {
    availability_of(rule.engine, Some(rule), folder, ports)
}
