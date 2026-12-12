//! `Availability`: whether an engine can be run here.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    Available,
    NotAvailable { why: String },
}
