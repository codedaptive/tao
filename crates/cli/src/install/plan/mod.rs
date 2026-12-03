//! The install plan, decided before anything is written and with no I/O of its own: which harnesses to wire, what
//! to place, which folder on the way to the state folder is refused and whether a later look still finds the folder
//! the walk found, the picker's dialogue on given streams, the paths the install record cannot hold, and the install
//! record's text and removal order.

mod choose_targets;
mod first_refused_folder;
mod folder_look;
mod look_again;
mod parse_record;
mod pick_harnesses;
mod plan_install;
mod record_text;
mod refused_folder_why;
mod state_folders;
mod unfit_for_record;
mod uninstall_order;
mod unrecordable_path;
mod windows_names_folder;

#[cfg(test)]
mod choose_targets_tests;
#[cfg(test)]
mod first_refused_folder_tests;
#[cfg(test)]
mod look_again_tests;
#[cfg(test)]
mod parse_record_tests;
#[cfg(test)]
mod pick_harnesses_tests;
#[cfg(test)]
mod plan_install_tests;
#[cfg(test)]
mod record_text_tests;
#[cfg(test)]
mod refused_folder_why_tests;
#[cfg(test)]
mod state_folders_tests;
#[cfg(test)]
mod unfit_for_record_tests;
#[cfg(test)]
mod uninstall_order_tests;
#[cfg(test)]
mod unrecordable_path_tests;
#[cfg(test)]
mod windows_names_folder_tests;

pub(crate) use choose_targets::choose_targets;
pub(crate) use first_refused_folder::first_refused_folder;
pub(crate) use folder_look::FolderLook;
pub(crate) use look_again::look_again;
pub(crate) use parse_record::parse_record;
pub(crate) use pick_harnesses::pick_harnesses;
pub(crate) use plan_install::plan_install;
pub(crate) use record_text::record_text;
pub(crate) use refused_folder_why::refused_folder_why;
pub(crate) use state_folders::state_folders;
pub(crate) use uninstall_order::uninstall_order;
pub(crate) use unrecordable_path::unrecordable_path;
pub(crate) use windows_names_folder::windows_names_folder;
