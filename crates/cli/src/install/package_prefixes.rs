//! `PACKAGE_PREFIXES`: where package managers put the programs they install.

/// The package-manager prefixes (Homebrew on Apple silicon, then `/usr/local`). A running binary under one belongs
/// to its package manager, so `cctao install` does not copy it (S-32).
#[cfg(not(windows))]
pub const PACKAGE_PREFIXES: &[&str] = &["/opt/homebrew", "/usr/local"];

/// None is known on Windows: `/opt/homebrew` and `/usr/local` are unix folders.
#[cfg(windows)]
pub const PACKAGE_PREFIXES: &[&str] = &[];
