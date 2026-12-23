// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::link_beside_top::link_beside_top;
use crate::types::Stop;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn sibling_listing_cases() {
    let parent = Path::new(FAKE_TOP);
    for (copy, expected) in [
        (Path::new("/"), Ok(())),
        (Path::new("owned/base"), Err(Stop::Failed {
            code: None,
            stderr: format!("cannot list {} to link beside the base copy: no such file or folder", parent.display()),
        })),
    ] {
        let mut links = vec![];
        assert_eq!(link_beside_top(&parent.join("head"), copy, &mut links, &FakeFiles::new()), expected, "{copy:?}");
        assert!(links.is_empty(), "{copy:?}");
    }
}
