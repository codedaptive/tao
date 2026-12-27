use super::{disk, look_folder_through_links, FolderLook, InstallPaths};
use crate::look_why::LookWhy;
use std::io;
use std::path::Path;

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
