mod is_shell_shebang;
mod parse_shellcheck;
mod read_shellcheck;
mod run_shellcheck;
mod run_shellcheck_with;
mod shebang_line;
mod is_shell_extension;
#[cfg(test)]
mod is_shell_extension_tests;
mod shell_files;
mod shell_files_with;
mod shellcheck_cmd;
mod shellcheck_entry;
mod shellcheck_refusal;
mod shellcheck_answered;
mod shellcheck_since;
mod shellcheck_since_below_2200;
mod shellcheck_since_check;
mod shellcheck_since_from_2200;
mod is_parse_failure;
#[cfg(test)]
mod is_parse_failure_tests;
mod shellcheck_version;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod is_shell_shebang_tests;
#[cfg(test)]
mod parse_shellcheck_tests;
#[cfg(test)]
mod read_shellcheck_tests;
#[cfg(test)]
mod run_shellcheck_tests;
#[cfg(test)]
mod run_shellcheck_with_tests;
#[cfg(test)]
mod shebang_line_tests;
#[cfg(test)]
mod shell_files_with_tests;
#[cfg(test)]
mod shellcheck_cmd_tests;
#[cfg(test)]
mod shellcheck_entry_tests;
#[cfg(test)]
mod shellcheck_refusal_tests;
#[cfg(test)]
mod shellcheck_answered_tests;
#[cfg(test)]
mod shellcheck_version_tests;

pub(crate) use is_shell_shebang::is_shell_shebang;
pub use parse_shellcheck::parse_shellcheck;
pub(crate) use read_shellcheck::read_shellcheck;
pub(crate) use run_shellcheck::run_shellcheck;
pub(crate) use run_shellcheck_with::run_shellcheck_with;
pub(crate) use shebang_line::shebang_line;
pub(crate) use is_shell_extension::is_shell_extension;
pub(crate) use shell_files::shell_files;
pub(crate) use shell_files_with::shell_files_with;
pub use shellcheck_cmd::shellcheck_cmd;
pub use shellcheck_entry::SHELLCHECK;
pub use shellcheck_refusal::shellcheck_refusal;
pub(crate) use is_parse_failure::is_parse_failure;
pub(crate) use shellcheck_answered::shellcheck_answered;
pub use shellcheck_version::shellcheck_version;
#[cfg(test)]
mod shell_files_tests;
