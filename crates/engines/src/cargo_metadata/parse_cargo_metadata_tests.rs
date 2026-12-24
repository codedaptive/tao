// codechi:test zut

use super::{parse_cargo_metadata, CargoPackage};
use procio::Output;
use std::path::PathBuf;

const PROBE: &str = "/Users/bob/devlop/team-tao/workcrews/engines/scratchpad/layers-probe/ws";
const W: &str = if cfg!(windows) { "C:/w" } else { "/w" };

enum Want {
    Packages(Vec<CargoPackage>),
    Manifests(Vec<PathBuf>),
    Refused(&'static str),
}

fn package(name: &str, path_dep: &str) -> CargoPackage {
    CargoPackage {
        name: name.to_string(),
        id: format!("path+file://{PROBE}/{name}#0.1.0"),
        default: true,
        manifest: PathBuf::from(format!("{PROBE}/{name}/Cargo.toml")),
        path_deps: vec![PathBuf::from(format!("{PROBE}/{path_dep}"))],
    }
}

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
    let no_paths = format!(r#"{{"packages":[{{"name":"a","id":"a#0.1.0",{at},"dependencies":[{{}},{{"path":null}}]}}],{defaults}}}"#);
    let bad_path = format!(r#"{{"packages":[{{"name":"a","id":"a#0.1.0",{at},"dependencies":[{{"path":5}}]}}],{defaults}}}"#);
    let bad_member = format!(r#"{{"packages":[{}],"workspace_default_members":[5]}}"#, entry("a"));
    let mut rows: Vec<(&str, Output, Want)> = vec![
        ("absent and null paths", output(0, no_paths.as_bytes(), b""), Want::Packages(vec![bare("a", true)])),
        ("numeric dependency path", output(0, bad_path.as_bytes(), b""), Want::Refused(r#""path":5"#)),
        ("numeric default member", output(0, bad_member.as_bytes(), b""), Want::Refused(r#""workspace_default_members":[5]"#)),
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
    if cfg!(unix) {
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
