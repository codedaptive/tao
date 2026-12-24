// codechi:test zut
use super::FakeFiles;
use ports::Files;

#[test]
fn write_new_mode_records_the_mode_as_passed() {
    let files = FakeFiles::new();
    let dir = files.make_temp_dir("record").unwrap();
    let files = files.with_file(dir.join("seed"), b"s");
    files.write_new_file(&dir, "none", b"x", None).unwrap();
    files.write_new_file(&dir, "given", b"x", Some(0o640)).unwrap();
    files.write_new_file(&dir, "raw", b"x", Some(0o1754)).unwrap();
    files.write_new_file(&dir, "gone", b"x", Some(0o600)).unwrap();
    files.remove_entry(&dir.join("gone")).unwrap();
    for (label, path, expected) in [
        ("no mode passed", dir.join("none"), Some(None)),
        ("mode passed", dir.join("given"), Some(Some(0o640))),
        ("mode kept as passed, unmasked", dir.join("raw"), Some(Some(0o1754))),
        ("record outlives removal", dir.join("gone"), Some(Some(0o600))),
        ("never written", dir.join("never"), None),
        ("made by with_file, not write_new_file", dir.join("seed"), None),
    ] {
        assert_eq!(files.write_new_mode(path), expected, "{label}");
    }
}
