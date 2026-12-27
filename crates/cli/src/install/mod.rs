use crate::look_why::LookWhy;
use std::io;
use std::path::Path;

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

pub(crate) use disk::{
    apply_install, apply_uninstall, detect_harnesses, look_folder, look_folder_through_links, make_dirs, open_record,
    read_record_text, remove_running_binary,
};
pub(crate) use plan::{
    choose_targets, parse_record, pick_harnesses, plan_install, record_text, uninstall_order, unrecordable_path, FolderLook,
};

pub(crate) fn check_record<'a>(
    home: &Path,
    paths: &mut InstallPaths,
    through_links: bool,
    look: &'a dyn Fn(&Path) -> io::Result<FolderLook>,
) -> io::Result<impl FnMut() -> io::Result<()> + 'a> {
    let inspect = move |folder: &Path| match look(folder)? {
        FolderLook::Refused(LookWhy::SymbolicLink | LookWhy::ReparsePoint) if through_links => {
            look_folder_through_links(folder)
        }
        seen => Ok(seen),
    };
    let mut looked = disk::check_state_folders(home, &paths.state_dir, &inspect)?;
    if through_links {
        paths.record = crate::home_files::follow_file(&paths.record).map_err(|why| {
            io::Error::new(
                io::ErrorKind::Other,
                format!("{} {why}, not the install record cctao install writes", paths.record.display()),
            )
        })?;
    }
    Ok(move || disk::recheck_state_folders(&mut looked, &inspect))
}
