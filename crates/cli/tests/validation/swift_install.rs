//! `SwiftInstall`: what a Swift install gives a user, for `cctao` in a swift-package case: the swift program to probe,
//! the narrow PATH that holds it (`cctao_path_for`) and the variables Swift needs beside PATH.
//! macOS: Apple's /usr/bin/swift. Linux: the swift on the PATH (the one the workflow installs). Windows: the
//! swift.exe on the PATH, in <root>\Toolchains\<version>\usr\bin, with the runtime folders under <root>\Runtimes and
//! SDKROOT, all of which a Swift program needs there.

use crate::cctao_path_for::cctao_path_for;

/// The swift program (a full path), the PATH to give `cctao` (swift's folder first, then the system folders) and the
/// variables to set over `cctao_env`.
pub struct SwiftInstall {
    pub swift: String,
    pub path: String,
    pub vars: Vec<(String, String)>,
}

impl SwiftInstall {
    /// /usr/bin/swift, not the first swift on the test's own PATH, where a codeteam shim can sit. Always Ok: an
    /// absent /usr/bin/swift is the case's NOT RUN (`absent_engine_reason`).
    #[cfg(target_os = "macos")]
    pub fn find() -> Result<SwiftInstall, String> {
        let swift = "/usr/bin/swift".to_string();
        Ok(SwiftInstall { path: cctao_path_for(&[&swift]), swift, vars: Vec::new() })
    }

    /// The swift on the PATH `cctao` gets (`cctao_path_folder`); Err naming swift when no folder holds it.
    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn find() -> Result<SwiftInstall, String> {
        let folder = crate::cctao_path_folder::cctao_path_folder("swift").ok_or("swift is not on the PATH")?;
        let swift = std::path::Path::new(&folder).join("swift").display().to_string();
        Ok(SwiftInstall { path: cctao_path_for(&[&swift]), swift, vars: Vec::new() })
    }

    /// The swift.exe on the PATH `cctao` gets, its toolchain's root four folders up, SDKROOT from this process, and each
    /// <root>\Runtimes\<version>\usr\bin holding swiftCore.dll (sorted). PATH is the toolchain folder, the runtime
    /// folders, then the system folders, each once; vars is SDKROOT. Err naming the first of these that is missing.
    #[cfg(windows)]
    pub fn find() -> Result<SwiftInstall, String> {
        use std::path::{Path, PathBuf};

        let bin = crate::cctao_path_folder::cctao_path_folder("swift").ok_or("swift.exe is not on the PATH")?;
        let swift = Path::new(&bin).join("swift.exe").display().to_string();
        let root = Path::new(&bin)
            .ancestors()
            .nth(4)
            .ok_or_else(|| format!("{bin} is not a toolchain's <root>\\Toolchains\\<version>\\usr\\bin"))?;
        let sdkroot = std::env::var("SDKROOT").ok().filter(|v| !v.is_empty()).ok_or("SDKROOT is not set")?;
        let mut dirs: Vec<PathBuf> = vec![PathBuf::from(&bin)];
        let system = std::env::split_paths(&cctao_path_for(&[])).collect::<Vec<PathBuf>>();
        for dir in runtime_folders(&root.join("Runtimes"))?.into_iter().chain(system) {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
        let path = std::env::join_paths(dirs)
            .expect("no folder holds a PATH separator")
            .into_string()
            .expect("the PATH is UTF-8");
        Ok(SwiftInstall { swift, path, vars: vec![("SDKROOT".to_string(), sdkroot)] })
    }
}

/// Each `runtimes`\<version>\usr\bin that holds swiftCore.dll, sorted; Err naming `runtimes` when it cannot be read or
/// none does.
#[cfg(windows)]
fn runtime_folders(runtimes: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let missing = || format!("no Swift runtime (swiftCore.dll in {}\\<version>\\usr\\bin)", runtimes.display());
    let mut dirs: Vec<std::path::PathBuf> = std::fs::read_dir(runtimes)
        .map_err(|_| missing())?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path().join("usr").join("bin"))
        .filter(|dir| dir.join("swiftCore.dll").is_file())
        .collect();
    if dirs.is_empty() {
        return Err(missing());
    }
    dirs.sort();
    Ok(dirs)
}
