//! `NotAvailableCause`: why a rule is not available, as a value its caller can match.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotAvailableCause {
    EngineNotOnPath,
    HelperNotOnPath,
    UnknownCheck,
    NoCargoProject,
    Other,
}
