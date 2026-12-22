// codechi:test zut
//! Unit test for layers_refusal.rs.

use super::layers_refusal;

#[test]
fn only_layers_is_let_through() {
    let cases = [
        ("cargo-metadata", "layers", None),
        ("swift-package", "layers", None),
        ("cargo-metadata", "layer", Some("cargo-metadata has one check, layers")),
        ("swift-package", "deps", Some("swift-package has one check, layers")),
    ];
    for (engine, check, want) in cases {
        assert_eq!(layers_refusal(engine, check).as_deref(), want, "{engine} {check}");
    }
}
