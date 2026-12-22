use crate::availability_of::availability_of;
use crate::{Availability, EnginePorts};
use rules::Engine;
use std::path::Path;

pub fn availability_in(engine: Engine, folder: &Path, ports: EnginePorts<'_>) -> Availability {
    availability_of(engine, None, folder, ports)
}
