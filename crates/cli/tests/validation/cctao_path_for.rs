//! `cctao_path_for`: the narrow PATH a Done 9 case gives `cctao`: only the folders that hold the programs it needs,
//! then the system folders (/usr/bin and /bin on unix; git's folder, then SystemRoot's System32 on Windows). A full
//! PATH has hung cctao's version probe, so no other folder is on it.

use crate::cctao_path_folder::cctao_path_folder;

/// The folders `cctao_path_folder` gives for each of `programs`, in order, each folder once, then the system folders
/// not already listed, joined as the platform's PATH. On unix the system folders are /usr/bin and /bin: they hold git,
/// and the tools engine launchers run (uname, dirname, readlink, Apple's swift). On Windows they are git's folder, when
/// git is found, then `%SystemRoot%\System32`, when SystemRoot is set: it holds the programs engine launchers run, such
/// as chcp. A program with no folder adds nothing.
pub fn cctao_path_for(programs: &[&str]) -> String {
    #[cfg(unix)]
    let system = ["/usr/bin".to_string(), "/bin".to_string()];
    #[cfg(not(unix))]
    let system = cctao_path_folder("git").into_iter().chain(
        std::env::var("SystemRoot").ok().map(|root| std::path::Path::new(&root).join("System32").display().to_string()),
    );
    let mut dirs: Vec<String> = Vec::new();
    for dir in programs.iter().filter_map(|program| cctao_path_folder(program)).chain(system) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    std::env::join_paths(dirs).expect("no folder holds a PATH separator").into_string().expect("the PATH is UTF-8")
}
