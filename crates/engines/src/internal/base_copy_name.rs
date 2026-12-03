//! `base_copy_name`: the folder name of a base copy in the system temp folder.

/// `cctao-base-<pid>-<n>`: the folder in the system temp folder that a check of process `pid` copies the base into,
/// `n` telling apart the copies one process makes.
pub(crate) fn base_copy_name(pid: u32, n: u64) -> String {
    format!("cctao-base-{pid}-{n}")
}
