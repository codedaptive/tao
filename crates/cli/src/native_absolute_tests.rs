// codechi:test zut
use crate::native_absolute::native_absolute;

#[test]
fn absolute_text_uses_the_platform_root_and_separators() {
    for slashed in ["/h/.local/bin", "/h//.local/bin/"] {
        assert_eq!(native_absolute(slashed), if cfg!(windows) { "C:\\h\\.local\\bin" } else { "/h/.local/bin" }, "{slashed}");
    }
}
