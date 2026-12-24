// codechi:test zut

use super::{layer_hits, LayerPackage, LayersSpec};
use crate::types::Hit;
use rules::RelPath;
use std::path::{Path, PathBuf};

fn package(manifest: &str, deps: &[&str]) -> LayerPackage {
    LayerPackage { manifest: PathBuf::from(manifest), deps: deps.iter().map(PathBuf::from).collect() }
}

fn hit(path: &str, what: &str) -> Hit {
    Hit { path: RelPath::new(path), line: None, col: None, what: what.to_string() }
}

#[test]
fn a_dependency_in_a_later_layer_is_a_hit() {
    let spec = LayersSpec {
        layers: vec!["libs".into(), "kits".into(), "apps".into()],
        place: vec![("libs/bridge".into(), 1)],
    };
    let core_on_ui = "libs/core (layer libs) depends on kits/ui (layer kits), a higher layer";
    let cases: [(&str, Vec<LayerPackage>, Vec<Hit>); 11] = [
        ("higher", vec![package("/w/libs/core/Cargo.toml", &["/w/kits/ui"])], vec![hit("libs/core/Cargo.toml", core_on_ui)]),
        ("same layer", vec![package("/w/libs/core/Cargo.toml", &["/w/libs/util"])], vec![]),
        ("lower", vec![package("/w/apps/web/Cargo.toml", &["/w/libs/core", "/w/kits/ui"])], vec![]),
        ("manifest outside /w", vec![package("/elsewhere/libs/core/Cargo.toml", &["/w/apps/web"])], vec![]),
        ("no parent", vec![package("/", &["/w/apps/web"])], vec![]),
        (
            "dependency order",
            vec![package("/w/libs/core/Cargo.toml", &["/w/kits/ui", "/w/apps/web"])],
            vec![
                hit("libs/core/Cargo.toml", core_on_ui),
                hit("libs/core/Cargo.toml", "libs/core (layer libs) depends on apps/web (layer apps), a higher layer"),
            ],
        ),
        ("dep outside /w", vec![package("/w/libs/core/Cargo.toml", &["/elsewhere/apps/x", "/w2/apps/x"])], vec![]),
        ("dep under no layer", vec![package("/w/libs/core/Cargo.toml", &["/w/tools/gen"])], vec![]),
        ("package under no layer", vec![package("/w/tools/gen/Cargo.toml", &["/w/apps/web"])], vec![]),
        (
            "listed twice",
            vec![
                package("/w/libs/core/Cargo.toml", &["/w/kits/ui", "/w/kits/ui"]),
                package("/w/libs/core/Cargo.toml", &["/w/kits/ui"]),
            ],
            vec![hit("libs/core/Cargo.toml", core_on_ui)],
        ),
        (
            "place key",
            vec![
                package("/w/libs/bridge/Cargo.toml", &["/w/kits/ui", "/w/apps/web", "/w/libs/core"]),
                package("/w/libs/core/Cargo.toml", &["/w/libs/bridge/x"]),
            ],
            vec![
                hit(
                    "libs/bridge/Cargo.toml",
                    "libs/bridge (layer kits) depends on apps/web (layer apps), a higher layer",
                ),
                hit(
                    "libs/core/Cargo.toml",
                    "libs/core (layer libs) depends on libs/bridge/x (layer kits), a higher layer",
                ),
            ],
        ),
    ];
    for (case, packages, want) in cases {
        assert_eq!(layer_hits(&spec, Path::new("/w"), &packages), want, "{case}");
    }
}
