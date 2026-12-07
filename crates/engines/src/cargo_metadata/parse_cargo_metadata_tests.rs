//! ZUT for parse_cargo_metadata.rs: two real cargo 1.95.0 answers (fixtures/commands.txt says how each was made) read
//! to their packages, and each refused output an error quoting what cargo printed. `workspace.json` is a virtual
//! workspace whose two packages, low and high, depend on each other by path, a dev-dependency included; `tao_workspace.json` is tao's
//! own workspace, read here to its packages' manifests. The other outputs are hand-built. The checks it shares with
//! `workspace_manifests` (exit, JSON, packages array, manifest_path) are proved in workspace_manifests_tests.rs; one
//! row here shows their refusal reaches this reader.

use super::{parse_cargo_metadata, CargoPackage};
use procio::Output;
use std::path::PathBuf;

const PROBE: &str = "/Users/bob/devlop/team-tao/workcrews/engines/scratchpad/layers-probe/ws";
/// An absolute folder on this platform: `/w` is not absolute on Windows.
const W: &str = if cfg!(windows) { "C:/w" } else { "/w" };

enum Want {
    Packages(Vec<CargoPackage>),
    Manifests(Vec<PathBuf>),
    /// A `ParseError` whose text starts "cargo metadata" and quotes this.
    Refused(&'static str),
}

fn package(name: &str, path_dep: &str) -> CargoPackage {
    CargoPackage {
        name: name.to_string(),
        manifest: PathBuf::from(format!("{PROBE}/{name}/Cargo.toml")),
        path_deps: vec![PathBuf::from(format!("{PROBE}/{path_dep}"))],
    }
}

fn output(code: i32, stdout: &[u8], stderr: &[u8]) -> Output {
    Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() }
}

fn tao_manifests() -> Vec<PathBuf> {
    ["cli", "engines", "procio", "rules", "report"]
        .iter()
        .map(|name| PathBuf::from(format!("/work/project/crates/{name}/Cargo.toml")))
        .collect()
}

#[test]
fn parse_cargo_metadata_cases() {
    let no_dependencies = format!(r#"{{"packages":[{{"manifest_path":"{W}/a/Cargo.toml"}}]}}"#);
    let dependencies_string = format!(r#"{{"packages":[{{"manifest_path":"{W}/a/Cargo.toml","dependencies":"x"}}]}}"#);
    let no_name = format!(r#"{{"packages":[{{"manifest_path":"{W}/a/Cargo.toml","dependencies":[]}}]}}"#);
    let mut rows: Vec<(&str, Output, Want)> = vec![
        ("no dependencies key", output(0, no_dependencies.as_bytes(), b""), Want::Refused("a/Cargo.toml")),
        ("dependencies not an array", output(0, dependencies_string.as_bytes(), b""), Want::Refused(r#""dependencies":"x""#)),
        ("no name key", output(0, no_name.as_bytes(), b""), Want::Refused(r#""dependencies":[]"#)),
        (
            "relative manifest_path",
            output(0, br#"{"packages":[{"manifest_path":"w/Cargo.toml","dependencies":[]}]}"#, b""),
            Want::Refused("w/Cargo.toml"),
        ),
    ];
    // The captures' paths are unix absolute paths, not absolute on Windows.
    if cfg!(unix) {
        // low depends on high; high's dev-dependency on low (kind "dev") is a path dependency too.
        let probe = vec![package("low", "high"), package("high", "low")];
        rows.push(("workspace", output(0, include_bytes!("fixtures/workspace.json"), b""), Want::Packages(probe)));
        rows.push(("tao", output(0, include_bytes!("fixtures/tao_workspace.json"), b""), Want::Manifests(tao_manifests())));
    }
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|(label, out, want)| {
            let got = parse_cargo_metadata(out);
            let ok = match (want, &got) {
                (Want::Packages(packages), Ok(read)) => read == packages,
                (Want::Manifests(manifests), Ok(read)) => {
                    read.iter().map(|package| package.manifest.clone()).collect::<Vec<_>>() == *manifests
                }
                (Want::Refused(quoted), Err(err)) => err.why.starts_with("cargo metadata") && err.why.contains(quoted),
                _ => false,
            };
            (!ok).then(|| format!("{label}: {got:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
