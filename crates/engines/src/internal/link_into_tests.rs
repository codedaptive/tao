// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::link_into::link_into;
use ports::Files;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn link_into_cases() {
    let top = Path::new(FAKE_TOP);
    let target = top.join("target");
    for (place, allowed) in [
        ("new/deep/link", true),
        ("empty", true),
        ("full", false),
        ("occupied", false),
        ("occupied/child", false),
    ] {
        let files = FakeFiles::new().with_file(target.join("item"), "linked").with_folder(top.join("empty"))
            .with_file(top.join("full/child"), "kept").with_file(top.join("occupied"), "original");
        let link = top.join(place);
        assert_eq!(link_into(&target, &link, &files).is_ok(), allowed, "{place}");
        if allowed {
            assert_eq!(files.read_text(&link.join("item")).unwrap(), "linked", "{place}");
            assert_eq!(files.resolve_dir(&link).unwrap(), target, "{place}");
        }
        assert_eq!(files.read_text(&top.join("occupied")).unwrap(), "original", "{place}");
        assert_eq!(files.read_text(&top.join("full/child")).unwrap(), "kept", "{place}");
    }
}
