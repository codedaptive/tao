//! What a change to a rule file loosened: the loosening, its kind, and the comparison of two rule files; the
//! exceptions a change brings and whose `[approvals]` judges it.

mod approvals_loosenings;
mod brought_exceptions;
mod brought_with_approvers;
mod covers_exception;
mod exception_loosenings;
mod field_loosenings;
mod governing_approvals;
mod kit_loosenings;
mod loosened;
mod loosening;
mod loosening_kind;
mod new_approver;
mod param_loosenings;
mod rule_loosening;
mod rule_loosenings;
mod set_loosenings;
mod settings_win_loosening;

#[cfg(test)]
mod approvals_loosenings_tests;
#[cfg(test)]
mod brought_exceptions_tests;
#[cfg(test)]
mod brought_with_approvers_tests;
#[cfg(test)]
mod covers_exception_tests;
#[cfg(test)]
mod exception_loosenings_tests;
#[cfg(test)]
mod field_loosenings_tests;
#[cfg(test)]
mod governing_approvals_tests;
#[cfg(test)]
mod kit_loosenings_tests;
#[cfg(test)]
mod loosened_tests;
#[cfg(test)]
mod loosening_kind_tests;
#[cfg(test)]
mod loosening_tests;
#[cfg(test)]
mod new_approver_tests;
#[cfg(test)]
mod param_loosenings_tests;
#[cfg(test)]
mod rule_loosening_tests;
#[cfg(test)]
mod rule_loosenings_tests;
#[cfg(test)]
mod set_loosenings_tests;
#[cfg(test)]
mod settings_win_loosening_tests;

pub use brought_exceptions::brought_exceptions;
pub use brought_with_approvers::brought_with_approvers;
pub use governing_approvals::governing_approvals;
pub use loosened::loosened;
pub use loosening::Loosening;
pub use loosening_kind::LooseningKind;
