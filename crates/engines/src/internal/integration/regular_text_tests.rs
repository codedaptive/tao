// codechi:test zit
use crate::entry::TempDir;
use crate::regular_text::regular_text;

#[test]
fn regular_text_reads_lossily_or_returns_none() {
    let temp = TempDir::write(&host::Disk, "regular", "bytes", "").unwrap();
    let file = temp.path.join("bytes");
    std::fs::write(&file, b"a\xffb").unwrap();
    for (path, text) in [(&file, Some("a\u{fffd}b")), (&temp.path, None), (&temp.path.join("missing"), None)] {
        assert_eq!(regular_text(path, crate::disk_ports::disk_ports().files).as_deref(), text, "{path:?}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(regular_text(&file, crate::disk_ports::disk_ports().files), None);
    }
}
