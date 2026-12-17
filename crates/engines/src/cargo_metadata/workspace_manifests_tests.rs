// codechi:test rit
//! ZUT for workspace_manifests.rs: two real cargo 1.95.0 answers (fixtures/commands.txt says how each was made) read
//! to their manifests, hand-built answers whose other fields are absent or wrong-typed still read, and each refused
//! output an error quoting what cargo printed.

use super::workspace_manifests;
use procio::Output;
use std::path::PathBuf;

const PROBE: &str = "/Users/bob/devlop/team-tao/workcrews/engines/scratchpad/layers-probe/ws";
/// An absolute folder on this platform: `/w` is not absolute on Windows.
const W: &str = if cfg!(windows) { "C:/w" } else { "/w" };

enum Want {
    Manifests(Vec<PathBuf>),
    /// A `ParseError` whose text starts "cargo metadata" and quotes this.
    Refused(&'static str),
}

fn output(code: i32, stdout: &[u8], stderr: &[u8]) -> Output {
    Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() }
}

fn w_manifest() -> Vec<PathBuf> {
    vec![PathBuf::from(format!("{W}/a/Cargo.toml"))]
}

#[test]
fn workspace_manifests_cases() {
    let bare = format!(r#"{{"packages":[{{"manifest_path":"{W}/a/Cargo.toml"}}]}}"#);
    let wrong_types = format!(r#"{{"packages":[{{"name":5,"manifest_path":"{W}/a/Cargo.toml","dependencies":"x"}}]}}"#);
    let not_cargo_toml = format!(r#"{{"packages":[{{"manifest_path":"{W}/Cargo.lock"}}]}}"#);
    let mut rows: Vec<(&str, Output, Want)> = vec![
        ("no name, no dependencies", output(0, bare.as_bytes(), b""), Want::Manifests(w_manifest())),
        ("wrong-typed name and dependencies", output(0, wrong_types.as_bytes(), b""), Want::Manifests(w_manifest())),
        ("non-zero exit", output(101, b"", b"error: offline fetch refused\n"), Want::Refused("error: offline fetch refused")),
        ("non-zero exit with JSON", output(1, br#"{"packages":[]}"#, b""), Want::Refused(r#"{"packages":[]}"#)),
        ("not JSON", output(0, b"error: could not find `Cargo.toml`", b""), Want::Refused("could not find `Cargo.toml`")),
        ("no packages array", output(0, br#"{"workspace_root":"/w"}"#, b""), Want::Refused("workspace_root")),
        ("packages not an array", output(0, br#"{"packages":{}}"#, b""), Want::Refused(r#"{"packages":{}}"#)),
        (
            "relative manifest_path",
            output(0, br#"{"packages":[{"manifest_path":"w/Cargo.toml"}]}"#, b""),
            Want::Refused("w/Cargo.toml"),
        ),
        ("manifest_path not a Cargo.toml", output(0, not_cargo_toml.as_bytes(), b""), Want::Refused("Cargo.lock")),
    ];
    // The captures' paths are unix absolute paths, not absolute on Windows.
    if cfg!(unix) {
        let probe = ["low", "high"].iter().map(|name| PathBuf::from(format!("{PROBE}/{name}/Cargo.toml"))).collect();
        let tao = ["cli", "engines", "procio", "rules", "report"]
            .iter()
            .map(|name| PathBuf::from(format!("/work/project/crates/{name}/Cargo.toml")))
            .collect();
        rows.push(("workspace", output(0, include_bytes!("fixtures/workspace.json"), b""), Want::Manifests(probe)));
        rows.push(("tao", output(0, include_bytes!("fixtures/tao_workspace.json"), b""), Want::Manifests(tao)));
    }
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|(label, out, want)| {
            let got = workspace_manifests(out);
            let ok = match (want, &got) {
                (Want::Manifests(manifests), Ok(read)) => read == manifests,
                (Want::Refused(quoted), Err(err)) => err.why.starts_with("cargo metadata") && err.why.contains(quoted),
                _ => false,
            };
            (!ok).then(|| format!("{label}: {got:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
