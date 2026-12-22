use std::io;
use std::path::{Path, PathBuf};

use crate::install::plan::{look_again, FolderLook};

pub(crate) fn recheck_state_folders(
    looked: &mut [(PathBuf, FolderLook)],
    look: &dyn Fn(&Path) -> io::Result<FolderLook>,
) -> io::Result<()> {
    for (folder, kept) in looked.iter_mut() {
        let now = look(folder)?;
        *kept = look_again(folder, *kept, now).map_err(|why| io::Error::new(io::ErrorKind::Other, why))?;
    }
    Ok(())
}
