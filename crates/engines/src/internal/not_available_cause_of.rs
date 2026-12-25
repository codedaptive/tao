use crate::entry_of::entry_of;
use crate::types::{NotAvailableCause, Stop};
use rules::Engine;

pub(crate) fn not_available_cause_of(stop: &Stop, engine: Engine) -> Option<NotAvailableCause> {
    match stop {
        Stop::NotOnPath { program } if entry_of(engine).needs.contains(&program.as_str()) => {
            Some(NotAvailableCause::EngineNotOnPath)
        }
        Stop::NotOnPath { .. } => Some(NotAvailableCause::HelperNotOnPath),
        Stop::UnknownCheck { .. } => Some(NotAvailableCause::UnknownCheck),
        Stop::NoCargoProject { .. } => Some(NotAvailableCause::NoCargoProject),
        Stop::NotAvailable { .. } | Stop::NotListed { .. } => Some(NotAvailableCause::Other),
        Stop::Failed { .. } | Stop::FailedBuild { .. } | Stop::NoFiles { .. } => None,
    }
}
