mod check_record;
mod disk;
mod harness;
mod harness_all;
mod harness_folder;
mod harness_from_name;
mod harness_name;
mod harness_skill_file;
mod host_from;
mod install_host;
mod install_host_real;
mod install_paths;
mod install_paths_under;
mod install_plan;
mod is_placed;
mod package_prefixes;
mod plan;
mod record_entry;
mod skill_text;

#[cfg(test)]
mod harness_all_tests;
#[cfg(test)]
mod harness_folder_tests;
#[cfg(test)]
mod harness_from_name_tests;
#[cfg(test)]
mod harness_name_tests;
#[cfg(test)]
mod harness_skill_file_tests;
#[cfg(test)]
mod host_from_tests;
#[cfg(test)]
mod install_paths_under_tests;
#[cfg(test)]
mod is_placed_tests;
#[cfg(test)]
mod skill_text_tests;

pub use harness::Harness;
pub use install_host::InstallHost;
pub use install_paths::InstallPaths;
pub use install_plan::InstallPlan;
pub use package_prefixes::PACKAGE_PREFIXES;
pub use record_entry::RecordEntry;
pub use skill_text::SKILL_TEXT;

pub(crate) use check_record::check_record;
pub(crate) use disk::{
    apply_install, apply_uninstall, detect_harnesses, look_folder, look_folder_through_links, make_dirs, open_record,
    read_record_text, remove_running_binary,
};
pub(crate) use plan::{
    choose_targets, parse_record, pick_harnesses, plan_install, record_text, uninstall_order, unrecordable_path, FolderLook,
};
