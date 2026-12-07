//! `SwiftInstall`: what a Swift install gives a user, for `cctao` in a swift-package case: the swift program to probe,
//! the narrow PATH that holds it (`cctao_path_for`) and the variables Swift needs beside PATH (`SwiftInstall::find`
//! finds them on each platform).

/// The swift program (a full path), the PATH to give `cctao` (swift's folder first, then on Windows Swift's runtime
/// folders, then the system folders) and the variables to set over `cctao_env`.
pub struct SwiftInstall {
    pub swift: String,
    pub path: String,
    pub vars: Vec<(String, String)>,
}
