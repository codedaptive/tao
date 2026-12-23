use crate::not_on_path_why::not_on_path_why;
use crate::types::{Availability, Stop};
use crate::unavailable::unavailable;
use rules::Engine;
use std::path::Path;

pub(crate) fn availability_from(engine: Engine, folder: Option<&Path>, on_path: impl Fn(&str) -> bool, ports: crate::EnginePorts<'_>) -> Availability {
    match unavailable(engine, folder, on_path, ports) {
        Some(Stop::NotAvailable { why }) => Availability::NotAvailable { why },
        Some(Stop::NotOnPath { program }) => Availability::NotAvailable { why: not_on_path_why(&program) },
        _ => Availability::Available,
    }
}
