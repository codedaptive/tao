mod go_patterns;
mod golangci_lint_entry;
mod golangci_lint_reads;
mod golangci_lint_refusal;
mod holds_go;
mod parse_golangci_lint;
mod run_golangci_lint;
mod unknown_linters;

#[cfg(test)]
mod go_patterns_tests;
#[cfg(test)]
mod golangci_lint_entry_tests;
#[cfg(test)]
mod golangci_lint_reads_tests;
#[cfg(test)]
mod golangci_lint_refusal_tests;
#[cfg(test)]
mod holds_go_tests;
#[cfg(test)]
mod parse_golangci_lint_tests;
#[cfg(test)]
mod run_golangci_lint_tests;
#[cfg(test)]
mod unknown_linters_tests;

pub(crate) use go_patterns::go_patterns;
pub use golangci_lint_entry::GOLANGCI_LINT;
pub(crate) use golangci_lint_reads::golangci_lint_reads;
pub(crate) use golangci_lint_refusal::golangci_lint_refusal;
pub(crate) use holds_go::holds_go;
pub use parse_golangci_lint::parse_golangci_lint;
pub(crate) use run_golangci_lint::run_golangci_lint;
pub(crate) use unknown_linters::unknown_linters;
