//! `ReportError`: why a report could not be built, and its trait impls.

mod report_error;
mod report_error_display;
mod report_error_source;

#[cfg(test)]
mod report_error_display_tests;
#[cfg(test)]
mod report_error_source_tests;
#[cfg(test)]
mod report_error_tests;

pub use report_error::ReportError;
