#[cfg(windows)]
pub(super) const ROOT: &str = r"C:\";
#[cfg(not(windows))]
pub(super) const ROOT: &str = "/";
