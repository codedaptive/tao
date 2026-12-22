use super::canonical_folder::canonical_folder;
use super::real_ports::real_ports;
use engines::Availability;
use rules::Engine;
use std::path::Path;

pub(crate) fn availability_at(engine: Engine, folder: &Path) -> Availability {
    match canonical_folder(folder) {
        Ok(canonical) => engines::availability_in(engine, &canonical, real_ports()),
        Err(why) => Availability::NotAvailable { why },
    }
}
