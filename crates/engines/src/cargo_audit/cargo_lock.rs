//! `CARGO_LOCK`: the name of the file cargo-audit reads. A constant with no behaviour, so it has no unit-test sibling.

/// The one file cargo-audit reads, at the rule file's folder: `has_lock` looks for it, `lock_listed` lists it and
/// `cargo_audit_cmd` passes it to `--file`.
pub(crate) const CARGO_LOCK: &str = "Cargo.lock";
