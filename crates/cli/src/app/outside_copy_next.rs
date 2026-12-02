//! `outside_copy_next`: the `next:` line on Windows when uninstall can neither remove nor move the binary it runs from.

use std::path::Path;

/// Says to run uninstall from a copy of `cctao.exe` outside `bin_dir`, so the placed file is not the running program.
pub(super) fn outside_copy_next(bin_dir: &Path) -> String {
    format!("Run cctao uninstall from a copy of cctao.exe outside {}.", bin_dir.display())
}
