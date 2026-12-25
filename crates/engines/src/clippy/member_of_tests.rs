// codechi:test zut
use super::member_of;

#[test]
fn member_of_reads_the_package_name_of_each_id_form() {
    for (package_id, expected) in [
        ("path+file:///work/ws/m01#0.1.0", "m01"),
        ("path+file:///work/ws/libs/11#m11@0.1.0", "m11"),
        ("registry+https://github.com/rust-lang/crates.io-index#serde@1.0.219", "serde"),
        ("git+https://example.com/kits/m12?branch=fix/one#0.1.0", "m12"),
        ("m13 0.1.0 (path+file:///work/ws/m13)", "m13"),
        ("", ""),
    ] {
        assert_eq!(member_of(package_id), expected, "{package_id:?}");
    }
}
