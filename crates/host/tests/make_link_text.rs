// codechi:test zit
use host::Disk;
use ports::Files;
#[cfg(windows)]
use ports::{DirEntry, FileKind};
use std::fs;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn make_link_keeps_the_target_text() {
    let fixture = Fixture(Disk.make_temp_dir("host-link-text").unwrap());
    let root = Disk.resolve_dir(&fixture.0).unwrap();
    let target = root.join("sub");
    fs::create_dir(&target).unwrap();
    let mut marked = target.clone().into_os_string();
    marked.push(std::path::MAIN_SEPARATOR_STR);
    let marked = PathBuf::from(marked);

    #[cfg(unix)]
    for (name, target) in [("plain", &target), ("marked", &marked)] {
        let link = root.join(name);
        assert_eq!(Disk.make_link(target, &link), Ok(()), "{name}");
        assert_eq!(fs::read_link(link).unwrap().as_os_str(), target.as_os_str(), "{name}");
    }

    #[cfg(windows)]
    {
        fs::write(target.join("entry.txt"), b"data").unwrap();
        let link = root.join("marked");
        assert_eq!(Disk.make_link(&marked, &link), Ok(()));
        assert_eq!(Disk.list(&link), Ok(vec![DirEntry { name: "entry.txt".into(), kind: FileKind::File }]));
    }
}
