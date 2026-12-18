use super::canonical_folder::canonical_folder;
use engines::Availability;
use rules::Engine;
use std::path::Path;

pub(crate) fn availability_at(engine: Engine, folder: &Path) -> Availability {
    match canonical_folder(folder) {
        Ok(canonical) => engines::availability_in(engine, &canonical),
        Err(why) => Availability::NotAvailable { why },
    }
}
