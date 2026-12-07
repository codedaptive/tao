//! `TempHome`: a folder the test made, removed when dropped, pass or fail. Cases use it as `cctao`'s home folder
//! (`HOME_VAR`: HOME, USERPROFILE on Windows), so no acceptance run reads the real .config or writes the real .local;
//! as a PATH folder that holds no engine; and as a working folder. It is empty except on Windows, where it holds empty
//! AppData\Roaming, AppData\Local and Documents folders: hadolint's config search at startup, even for `--version`,
//! calls getXdgDirectory and getUserDocumentsDirectory, and the stderr of two CI runs named both failing in
//! sHGetFolderPath: develop run 47103114384 ('getXdgDirectory:sHGetFolderPath: illegal operation (unsupported
//! operation)') and ci/cli-hadolint run 47143811704 ('getUserDocumentsDirectory:sHGetFolderPath: illegal operation').
//! Local is the folder `cctao_env` names in LOCALAPPDATA.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Tells apart the homes made by one test process, whose cases run on several threads at once.
static NEXT: AtomicUsize = AtomicUsize::new(0);

pub struct TempHome(PathBuf);

impl TempHome {
    /// A new folder under the system's temporary folder, named for this process and a counter. Empty, except on
    /// Windows, where it holds the empty AppData\Roaming, AppData\Local and Documents folders the module header gives
    /// the reasons for.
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
