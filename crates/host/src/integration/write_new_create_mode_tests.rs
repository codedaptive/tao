// codechi:test zit
use crate::write_new_through::write_new_through;
use crate::Disk;
use ports::Files;
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn write_new_through_creates_private_before_the_first_byte() {
    let root = Fixture(Disk.make_temp_dir("host-create-mode").unwrap());
    let path = root.0.join("new");
    let bytes = b"private";
    let first_mode = Cell::new(None);
    let modes = RefCell::new(Vec::new());
    write_new_through(
        &path,
        bytes,
        Some(0o640),
        |file, data| {
            assert_eq!(*modes.borrow(), [0o600]);
            file.write_all(data)
        },
        |file, m| {
            if first_mode.get().is_none() {
                first_mode.set(Some(file.metadata()?.mode() & 0o777));
            }
            modes.borrow_mut().push(m);
            file.set_permissions(PermissionsExt::from_mode(m))
        },
    )
    .unwrap();
    assert_eq!(first_mode.get(), Some(0o600));
    assert_eq!(modes.into_inner(), [0o600, 0o640]);
    assert_eq!(path.metadata().unwrap().mode() & 0o777, 0o640);
    assert_eq!(fs::read(path).unwrap(), bytes);
}
