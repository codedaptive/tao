// codechi:test zit
use crate::entry::TempDir;
use crate::make_junction::make_junction;
use std::io::ErrorKind;

#[test]
fn junction_creation_and_size_errors() {
    let temp = TempDir::write("junction", "occupied", "keep").unwrap();
    let link = temp.path.join("link");
    for (target, place, expected) in [
        (temp.path.clone(), temp.path.join("occupied"), ErrorKind::AlreadyExists),
        (temp.path.join("a".repeat(32768)), link.clone(), ErrorKind::InvalidInput),
    ] {
        assert_eq!(make_junction(&target, &place).unwrap_err().kind(), expected, "{place:?}");
    }
    assert!(!link.exists());
}
