//! `ImportMode`: what `cctao import ruff` does.

/// Import the project's ruff settings (`Import`), print what that would do and change nothing (`DryRun`,
/// `--dry-run`), or put the last import of the repository back (`Restore`, `--restore`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Import,
    DryRun,
    Restore,
}
