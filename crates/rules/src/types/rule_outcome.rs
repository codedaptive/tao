//! `RuleOutcome`: what running one rule's engine came to. Built by engines, read by report; it lives here because
//! report must not depend on engines.

use super::{Engine, Finding};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleOutcome {
    /// The engine ran; these are its findings, possibly none.
    Findings(Vec<Finding>),
    /// The engine, or what the rule needs, is absent. Never "clean".
    NotAvailable { rule: String, engine: Engine, why: String },
    /// The engine ran and failed: its exit code if it had one (`null` when it had none), its stderr as captured.
    Failed { rule: String, engine: Engine, code: Option<i32>, stderr: String },
}
