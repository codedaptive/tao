//! `cctao_path_for`: the narrow PATH a Done 9 case gives `cctao`: only the folders that hold the programs it needs,
//! then the system folders (/usr/bin and /bin on unix, git's folder on Windows). A full PATH has hung cctao's version
//! probe, so no other folder is on it.

use crate::cctao_path_folder::cctao_path_folder;

/// The folders `cctao_path_folder` gives for each of `programs`, in order, each folder once, then the system folders
/// not already listed, joined as the platform's PATH. On unix the system folders are /usr/bin and /bin: they hold git,
/// and the tools engine launchers run (uname, dirname, readlink, Apple's swift). On Windows it is git's folder, when
/// git is found. A program with no folder adds nothing.
pub fn cctao_path_for(programs: &[&str]) -> String {
    #[cfg(unix)]
    let system = ["/usr/bin".to_string(), "/bin".to_string()];
    #[cfg(not(unix))]
    let system = cctao_path_folder("git");
    let mut dirs: Vec<String> = Vec::new();
    for dir in programs.iter().filter_map(|program| cctao_path_folder(program)).chain(system) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    std::env::join_paths(dirs).expect("no folder holds a PATH separator").into_string().expect("the PATH is UTF-8")
}
