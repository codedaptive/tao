//! `engine_free_path`: the PATH an off-PATH case gives `cctao`: it finds git, which acceptance needs, and no engine.

use std::path::Path;

use crate::cctao_path_folder::cctao_path_folder;

/// A PATH that gives `cctao` git and no engine. On unix it is `folder` alone, holding a link named `git` to the real
/// git file, found from the folder that gives `cctao` git (`cctao_path_folder`) and canonicalized: that folder may
/// hold engines too (Homebrew's bin), so it is never on the PATH. Off unix a link needs admin rights or developer mode,
/// so the PATH is git's own folder (the folder that gives cctao git; on a standard install, its cmd folder) and
/// `folder` is unused. The caller owns `folder` (a `TempHome`, removed when dropped). Panics when no git is found.
pub fn engine_free_path(folder: &Path) -> String {
    let git_dir = cctao_path_folder("git").expect("acceptance needs git on the PATH cctao gets; none was found");
    #[cfg(unix)]
    let dir = {
        let git = std::fs::canonicalize(Path::new(&git_dir).join("git"))
            .unwrap_or_else(|e| panic!("could not resolve git in {git_dir}: {e}"));
        let link = folder.join("git");
        std::os::unix::fs::symlink(&git, &link)
            .unwrap_or_else(|e| panic!("could not link {} to {}: {e}", link.display(), git.display()));
        folder.to_path_buf()
    };
    #[cfg(not(unix))]
    let dir = {
        let _ = folder;
        std::path::PathBuf::from(git_dir)
    };
    std::env::join_paths([dir])
        .expect("a temporary or git folder holds no PATH separator")
        .into_string()
        .expect("the PATH is UTF-8")
}
