//! `TempHome`: a folder made for one run of `cctao` to use as its home folder (`HOME_VAR`: HOME, USERPROFILE on
//! Windows), so no acceptance run reads the real .config or writes the real .local. Removed when dropped, pass or
//! fail. It is empty except on Windows, where it holds empty AppData\Roaming, AppData\Local and Documents folders:
//! hadolint's config search at startup, even for `--version`, asks Windows for Roaming (GHC's getXdgDirectory and
//! getAppUserDataDirectory) and Documents (getUserDocumentsDirectory), and SHGetFolderPath builds each from
//! USERPROFILE and fails when it is missing. Local is the folder `cctao_env` names in LOCALAPPDATA.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Tells apart the homes made by one test process, whose cases run on several threads at once.
static NEXT: AtomicUsize = AtomicUsize::new(0);

pub struct TempHome(PathBuf);

impl TempHome {
    /// A new folder under the system's temporary folder, named for this process and a counter. Empty, except on
    /// Windows, where it holds empty AppData\Roaming, AppData\Local and Documents folders. hadolint's config search
    /// at startup asks Windows for Roaming (getXdgDirectory, getAppUserDataDirectory) and Documents
    /// (getUserDocumentsDirectory); SHGetFolderPath builds them from USERPROFILE and fails when they are missing.
    /// Local is the folder `cctao_env` names in LOCALAPPDATA.
    pub fn new() -> TempHome {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("cctao-validation-home-{}-{n}", std::process::id()));
        std::fs::create_dir(&dir).unwrap_or_else(|e| panic!("could not make {}: {e}", dir.display()));
        if cfg!(windows) {
            for sub in [r"AppData\Roaming", r"AppData\Local", "Documents"] {
                let known = dir.join(sub);
                std::fs::create_dir_all(&known).unwrap_or_else(|e| panic!("could not make {}: {e}", known.display()));
            }
        }
        TempHome(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
