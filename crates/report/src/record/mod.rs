//! The per-rule record: every rule's state, findings and silenced count, and why a rule was set aside.

mod rules_record;
mod set_aside_why;

#[cfg(test)]
mod rules_record_tests;
#[cfg(test)]
mod set_aside_why_tests;

pub use set_aside_why::set_aside_why;

pub(crate) use rules_record::rules_record;
