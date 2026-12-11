//! Building the report: the entry points cli calls, the assembly from the rules' outcomes, the counts, and the
//! report's text form.

mod assemble_report_checked;
mod build_report_compared;
mod build_report_compared_checked;
mod build_report_with_no_files;
mod build_report_with_no_files_checked;
mod counts_of;
mod expired_entry;
mod list_lengths;
mod out_of_play;
mod render_text;
mod report;
mod report_day;
mod report_with_settings_silenced;
mod stderr_tail;
mod watch_ids;

#[cfg(test)]
mod assemble_report_checked_tests;
#[cfg(test)]
mod counts_of_tests;
#[cfg(test)]
mod expired_entry_tests;
#[cfg(test)]
mod out_of_play_tests;
#[cfg(test)]
mod render_text_tests;
#[cfg(test)]
mod report_tests;
#[cfg(test)]
mod report_with_settings_silenced_tests;
#[cfg(test)]
mod stderr_tail_tests;
#[cfg(test)]
mod watch_ids_tests;

pub use build_report_compared::build_report_compared;
pub use build_report_compared_checked::build_report_compared_checked;
pub use build_report_with_no_files::build_report_with_no_files;
pub use build_report_with_no_files_checked::build_report_with_no_files_checked;
pub use out_of_play::out_of_play;
pub use render_text::render_text;
pub use report::Report;

use assemble_report_checked::assemble_report_checked;
use expired_entry::expired_entry;
use list_lengths::ListLengths;
use report_day::ReportDay;
use stderr_tail::stderr_tail;
use watch_ids::watch_ids;
