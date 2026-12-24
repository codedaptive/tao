// codechi:test zut
use super::install_host_real_tests::{abs, gone};
use super::is_placed::is_placed;

#[test]
fn is_placed_compares_canonical_paths() {
    for (case, placed, expected) in [
        ("canonicalize failed", gone(), false),
        ("same path", Ok(abs("/opt/tools/cctao")), true),
        ("distinct path", Ok(abs("/other/tools/cctao")), false),
        #[cfg(unix)]
        ("ASCII case differs", Ok(abs("/opt/tools/CCTAO")), false),
        #[cfg(windows)]
        ("ASCII case differs", Ok(abs("/opt/tools/CCTAO")), true),
    ] {
        assert_eq!(is_placed(placed, &abs("/opt/tools/cctao")), expected, "{case}");
    }
}
