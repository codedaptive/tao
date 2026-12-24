// codechi:test zut
use super::FakeFiles;
use ports::Files;

#[test]
fn write_new_file_modes() {
    let files = FakeFiles::new();
    let dir = files.make_temp_dir("modes").unwrap();
    let files = files.with_file(dir.join("seed"), b"seed");
    files.write_new_file(&dir, "default", b"x", None).unwrap();
    files.write_new_file(&dir, "masked", b"x", Some(0o1754)).unwrap();
    for name in ["removed", "replaced", "original"] {
        files.write_new_file(&dir, name, b"x", Some(0o600)).unwrap();
    }
    files.remove_entry(&dir.join("removed")).unwrap();
    files.write_new_file(&dir, "removed", b"new", None).unwrap();
    let source = files.write_new_file(&dir, "source", b"new", None).unwrap();
    files.rename(&source, &dir.join("replaced")).unwrap();
    let files = files.with_hard_link(dir.join("alias"), dir.join("original"));
    for (row, name, expected) in [
        ("no explicit mode", "default", 0o644),
        ("masked mode", "masked", 0o754),
        ("with_file", "seed", 0o644),
        ("remove and recreate", "removed", 0o644),
        ("replace by rename", "replaced", 0o644),
        ("hard link shares mode", "alias", 0o600),
    ] {
        assert_eq!(files.read_info(&dir.join(name)).map(|info| info.mode), Ok(Some(expected)), "{row}");
    }
}
