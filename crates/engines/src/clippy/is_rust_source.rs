//! `is_rust_source`: whether a file is a Rust source clippy checks.

use std::path::Path;

/// True when `path`'s extension is exactly `rs`. Case counts: cargo builds `.rs` files only.
pub(crate) fn is_rust_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "rs")
}
