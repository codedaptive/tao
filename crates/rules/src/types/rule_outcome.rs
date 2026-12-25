//! `RuleOutcome`: what running one rule's engine came to. Built by engines, read by report; it lives here because
//! report must not depend on engines.

use super::{Engine, Finding};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleOutcome {
    /// The engine ran; these are its findings, possibly none.
    Findings(Vec<Finding>),
    /// The engine, or what the rule needs, is absent. Never "clean".
    NotAvailable { rule: String, engine: Engine, why: String },
    Failed { rule: String, engine: Engine, code: Option<i32>, stderr: String, errors: Vec<String> },
}
