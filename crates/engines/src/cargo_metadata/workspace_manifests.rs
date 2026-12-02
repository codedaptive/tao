//! `workspace_manifests`: the manifest of each workspace package, read from `cargo metadata`'s JSON.

use crate::printed_start::printed_start;
use crate::types::ParseError;
use procio::Output;
use serde_json::Value;
use std::path::PathBuf;

/// Each `packages[].manifest_path` of cargo metadata's output `out`, in output order. It reads no other field, whatever
/// that field holds. A non-zero exit, stdout that is not JSON, no `packages` array, or a `manifest_path` that is not
/// an absolute path to a `Cargo.toml` is a `ParseError` quoting `printed_start`.
pub fn workspace_manifests(out: &Output) -> Result<Vec<PathBuf>, ParseError> {
    let fail = |what: &str| ParseError { why: format!("cargo metadata {what}: {}", printed_start(out)) };
    if out.code != Some(0) {
        return Err(fail("did not exit 0"));
    }
    let metadata: Value = serde_json::from_slice(&out.stdout).map_err(|_| fail("printed no JSON"))?;
    let packages = metadata.get("packages").and_then(Value::as_array).ok_or_else(|| fail("printed no packages array"))?;
    packages
        .iter()
        .map(|package| {
            package
                .get("manifest_path")
                .and_then(Value::as_str)
                .map(PathBuf::from)
                .filter(|manifest| manifest.is_absolute() && manifest.file_name() == Some("Cargo.toml".as_ref()))
                .ok_or_else(|| fail("printed a manifest_path that is not an absolute path to a Cargo.toml"))
        })
        .collect()
}
