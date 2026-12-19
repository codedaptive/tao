// codechi:test zut
//! ZUT for parse_cargo_metadata.rs: two real cargo 1.95.0 answers (fixtures/commands.txt says how each was made) read
//! to their packages, and each refused output an error quoting what cargo printed. `workspace.json` is a virtual
//! workspace whose two packages, low and high, both default members, depend on each other by path, a dev-dependency
//! included; `tao_workspace.json` is tao's own workspace, read here to its packages' manifests. The other outputs are
//! hand-built: each refused one lacks only what its label names, and one workspace has a default member and a member
//! that is not. The checks it shares with `workspace_manifests` (exit, JSON, packages array, manifest_path) are proved
//! in workspace_manifests_tests.rs; one row here shows their refusal reaches this reader.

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

/// A package of the `workspace` fixture: its id is the literal text cargo printed there.
fn package(name: &str, path_dep: &str) -> CargoPackage {
    CargoPackage {
        name: name.to_string(),
        id: format!("path+file://{PROBE}/{name}#0.1.0"),
        default: true,
        manifest: PathBuf::from(format!("{PROBE}/{name}/Cargo.toml")),
        path_deps: vec![PathBuf::from(format!("{PROBE}/{path_dep}"))],
    }
}

/// A hand-built package `name` at `W/name` with no dependencies.
fn bare(name: &str, default: bool) -> CargoPackage {
    CargoPackage {
        name: name.to_string(),
        id: format!("{name}#0.1.0"),
        default,
        manifest: PathBuf::from(format!("{W}/{name}/Cargo.toml")),
        path_deps: Vec::new(),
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
    let at = format!(r#""manifest_path":"{W}/a/Cargo.toml""#);
    let defaults = r#""workspace_default_members":["a#0.1.0"]"#;
    let no_dependencies = format!(r#"{{"packages":[{{"name":"a","id":"a#0.1.0",{at}}}],{defaults}}}"#);
    let dependencies_string = format!(r#"{{"packages":[{{"name":"a","id":"a#0.1.0",{at},"dependencies":"x"}}],{defaults}}}"#);
    let no_name = format!(r#"{{"packages":[{{"id":"a#0.1.0",{at},"dependencies":[]}}],{defaults}}}"#);
    let no_id = format!(r#"{{"packages":[{{"name":"a",{at},"dependencies":[]}}],{defaults}}}"#);
    let no_defaults = format!(r#"{{"packages":[{{"name":"a","id":"a#0.1.0",{at},"dependencies":[]}}]}}"#);
    let entry = |name: &str| format!(r#"{{"name":"{name}","id":"{name}#0.1.0","manifest_path":"{W}/{name}/Cargo.toml","dependencies":[]}}"#);
    let one_default = format!(r#"{{"packages":[{},{}],"workspace_default_members":["top#0.1.0"]}}"#, entry("top"), entry("m"));
    let mut rows: Vec<(&str, Output, Want)> = vec![
        ("no dependencies key", output(0, no_dependencies.as_bytes(), b""), Want::Refused("a/Cargo.toml")),
        ("dependencies not an array", output(0, dependencies_string.as_bytes(), b""), Want::Refused(r#""dependencies":"x""#)),
        ("no name key", output(0, no_name.as_bytes(), b""), Want::Refused(r#"{"id":"a#0.1.0""#)),
        ("no id key", output(0, no_id.as_bytes(), b""), Want::Refused(r#"{"name":"a","manifest_path""#)),
        ("no workspace_default_members", output(0, no_defaults.as_bytes(), b""), Want::Refused(r#""dependencies":[]}]}"#)),
        (
            "relative manifest_path",
            output(0, br#"{"packages":[{"manifest_path":"w/Cargo.toml","dependencies":[]}]}"#, b""),
            Want::Refused("w/Cargo.toml"),
        ),
        ("one default member of two", output(0, one_default.as_bytes(), b""), Want::Packages(vec![bare("top", true), bare("m", false)])),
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
