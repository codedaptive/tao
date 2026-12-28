// codechi:test zut
use super::is_shell_extension::is_shell_extension;
use std::ffi::OsStr;

#[test]
fn is_shell_extension_cases() {
    for (ext, expected) in [("sh", true), ("bash", true), ("ksh", true), ("dash", true), ("zsh", false), ("py", false), ("SH", false), ("", false)] {
        assert_eq!(is_shell_extension(OsStr::new(ext)), expected, "{ext}");
    }
}
