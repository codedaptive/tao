// codechi:test zit
//! Unit test for layer_of.rs.

use super::{layer_of, LayersSpec};

fn spec(layers: &[&str], place: &[(&str, usize)]) -> LayersSpec {
    LayersSpec {
        layers: layers.iter().map(|folder| folder.to_string()).collect(),
        place: place.iter().map(|(folder, at)| (folder.to_string(), *at)).collect(),
    }
}

#[test]
fn the_deepest_folder_holding_rel_gives_its_layer() {
    let nested = spec(&["packages/libs", "packages", "apps"], &[]);
    let moot = spec(
        &["packages/libs", "packages/kits", "packages/apple", "apps"],
        &[("packages/libs/LatticeLib/rust-providers", 1)],
    );
    let cases = [
        (&nested, "packages/libs/a", Some(0)),
        (&nested, "packages/libs", Some(0)),
        (&nested, "packages/x", Some(1)),
        (&nested, "packages", Some(1)),
        (&nested, "apps/web/ui", Some(2)),
        (&nested, "tools/x", None),
        (&nested, "", None),
        (&nested, "packages/libsx", Some(1)),
        (&nested, "appsx/web", None),
        (&nested, "app", None),
        (&moot, "packages/libs/LatticeLib/rust-providers/x", Some(1)),
        (&moot, "packages/libs/LatticeLib/rust-providers", Some(1)),
        (&moot, "packages/libs/LatticeLib", Some(0)),
        (&moot, "packages/libs/LatticeLib/rust-providersx", Some(0)),
        (&moot, "packages/apple/App", Some(2)),
    ];
    for (given, rel, want) in cases {
        assert_eq!(layer_of(given, rel), want, "{rel} in {given:?}");
    }
}
