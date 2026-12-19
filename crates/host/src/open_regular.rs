use std::fs::File;
use std::path::Path;

pub(crate) fn open_regular(path: &Path) -> Option<File> {
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt;
        if !path.symlink_metadata().ok()?.is_file() {
            return None;
        }
        File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?
    };
    #[cfg(windows)]
    let file = {
        use crate::open_entry_itself::open_entry_itself;
        use crate::opened::Opened;
        match open_entry_itself(path).ok()? {
            Opened::Link => return None,
            Opened::Entry { read, .. } => read,
        }
    };
    file.metadata().ok()?.is_file().then_some(file)
}
