//! The install steps that touch the disk: finding harnesses, checking the state folders and looking at them again,
//! making folders, reading the install record, writing a file through a temporary file, placing and removing.
//! None has a ZUT (each reads or writes the disk); the zone integration target `tests/install` covers them.

mod apply_install;
mod apply_uninstall;
mod check_state_folders;
mod detect_harnesses;
mod look_folder;
mod make_dirs;
mod read_record_text;
mod recheck_state_folders;
mod remove_running_binary;
mod write_through_temp;

pub(crate) use apply_install::apply_install;
pub(crate) use apply_uninstall::apply_uninstall;
pub(crate) use check_state_folders::check_state_folders;
pub(crate) use detect_harnesses::detect_harnesses;
pub(crate) use look_folder::look_folder;
pub(crate) use make_dirs::make_dirs;
pub(crate) use read_record_text::read_record_text;
pub(crate) use recheck_state_folders::recheck_state_folders;
pub(crate) use remove_running_binary::remove_running_binary;
pub(crate) use write_through_temp::write_through_temp;
