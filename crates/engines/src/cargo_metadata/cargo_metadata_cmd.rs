//! `cargo_metadata_cmd`: the `cargo metadata` read of a workspace's packages, as a command.

use procio::Cmd;
use std::path::Path;

/// `cargo metadata --no-deps --format-version 1 --offline`, then `--manifest-path <manifest>` when one is given, run in
/// `cwd`. `--no-deps` lists only the workspace's own packages and `--offline` forbids a fetch, so nothing reaches the
/// network. The layers flow (`run_cargo_metadata`) names each manifest; clippy's conf check (`clippy_conf_free`) names
/// none and runs it in the Cargo root.
pub fn cargo_metadata_cmd(cwd: &Path, manifest: Option<&Path>) -> Cmd {
    let mut args = vec!["metadata".into(), "--no-deps".into(), "--format-version".into(), "1".into(), "--offline".into()];
    if let Some(manifest) = manifest {
        args.extend(["--manifest-path".into(), manifest.into()]);
    }
    Cmd {
        args,
        cwd: Some(cwd.to_path_buf()),
        ..Cmd::new("cargo")
    }
}
