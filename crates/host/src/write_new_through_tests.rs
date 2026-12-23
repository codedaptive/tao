// codechi:test zit
use crate::write_new_through::write_new_through;
use crate::Disk;
use ports::Files;
use std::cell::RefCell;
use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Set(u32),
    Write,
}

#[test]
fn write_new_through_orders_operations_and_cleans_up_failures() {
    use Step::{Set, Write};
    let folder = Fixture(Disk.make_temp_dir("host-write").unwrap());
    for (name, mode, fail, expected) in [
        ("writer", None, Some(Write), vec![Write]),
        #[cfg(unix)]
        ("first-set", Some(0o640), Some(Set(0o600)), vec![Set(0o600)]),
        #[cfg(unix)]
        ("last-set", Some(0o640), Some(Set(0o640)), vec![Set(0o600), Write, Set(0o640)]),
        ("existing", Some(0o640), None, vec![]),
        #[cfg(unix)]
        ("explicit", Some(0o640), None, vec![Set(0o600), Write, Set(0o640)]),
        ("default", None, None, vec![Write]),
    ] {
        let path = folder.0.join(name);
        if name == "existing" {
            fs::write(&path, b"keep").unwrap();
        }
        let calls = RefCell::new(Vec::new());
        let record = |step| {
            calls.borrow_mut().push(step);
            if Some(step) == fail { Err(std::io::Error::from(ErrorKind::Other)) } else { Ok(()) }
        };
        let result = write_new_through(
            &path,
            b"data",
            mode,
            |file, bytes| {
                record(Write)?;
                file.write_all(bytes)
            },
            |_, m| record(Set(m)),
        );
        assert_eq!(calls.into_inner(), expected, "{name}");
        if name == "existing" {
            assert_eq!(result.unwrap_err().kind(), ErrorKind::AlreadyExists, "{name}");
            assert_eq!(fs::read(path).unwrap(), b"keep", "{name}");
        } else if fail.is_some() {
            assert_eq!(result.unwrap_err().kind(), ErrorKind::Other, "{name}");
            assert!(!path.try_exists().unwrap(), "{name}");
        } else {
            assert_eq!(result.map_err(|error| error.kind()), Ok(()), "{name}");
            assert_eq!(fs::read(path).unwrap(), b"data", "{name}");
        }
    }
}
