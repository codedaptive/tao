// codechi:test zut
use super::FakeFiles;
use ports::Files;
use std::path::Path;

#[test]
fn fake_identity_is_zero_and_a_counter() {
    let files = FakeFiles::new()
        .with_file("one", b"same")
        .with_file("two", b"same")
        .with_hard_link("alias", "one");
    let [a, b, alias] = ["one", "two", "alias"].map(|name| {
        let (device, id) = files.read_info(Path::new(name)).unwrap().identity.unwrap();
        assert_eq!(device, 0, "{name}");
        id
    });
    assert_ne!(a, b, "distinct files");
    assert_eq!(alias, a, "hard link to one");
}
