// codechi:test zit
use crate::entry::TempDir;
use crate::make_link::make_link;
use std::fs;

#[test]
fn links_create_parents_but_never_replace_occupied_paths() {
    let temp = TempDir::write("links", "target", "linked").unwrap();
    let target = temp.path.join("target");
    let nested = temp.path.join("new/deep/link");
    make_link(&target, &nested).unwrap();
    assert_eq!(fs::read_to_string(&nested).unwrap(), "linked");
    let file = temp.path.join("occupied");
    fs::write(&file, "keep").unwrap();
    for place in [file.join("child"), temp.path.join("new"), file.clone()] {
        assert!(make_link(&target, &place).is_err(), "{place:?}");
    }
    #[cfg(windows)]
    assert_eq!(make_link(&temp.path.join("missing"), &temp.path.join("other")).unwrap_err().kind(),
        std::io::ErrorKind::NotFound);
    assert_eq!(fs::read_to_string(&file).unwrap(), "keep");
    assert_eq!(fs::read_to_string(nested).unwrap(), "linked");
    fs::remove_file(file).unwrap();
    fs::remove_dir_all(temp.path.join("new")).unwrap();
}
