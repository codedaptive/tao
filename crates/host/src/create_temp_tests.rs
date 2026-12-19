// codechi:test zut
use crate::create_temp::create_temp;
use crate::temp_entry::TempEntry;
use ports::FileError;
use std::cell::RefCell;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

struct FakeEntry {
    results: RefCell<std::vec::IntoIter<io::Result<()>>>,
    paths: RefCell<Vec<PathBuf>>,
}

impl TempEntry for FakeEntry {
    fn create(&self, path: &Path) -> io::Result<()> {
        self.paths.borrow_mut().push(path.to_owned());
        self.results.borrow_mut().next().unwrap_or(Ok(()))
    }
}

#[test]
fn create_temp_cases() {
    let mut failed = Vec::new();
    for (name, results, attempts) in [
        ("taken", vec![Err(ErrorKind::AlreadyExists.into()), Ok(())], 2),
        ("denied", vec![Err(io::Error::new(ErrorKind::PermissionDenied, "denied"))], 1),
    ] {
        let entry = FakeEntry {
            results: RefCell::new(results.into_iter()),
            paths: RefCell::default(),
        };
        let result = create_temp("probe", None, &entry);
        let paths = entry.paths.into_inner();
        let correct = match paths.as_slice() {
            [first, next] => first != next && result == Ok(next.clone()),
            [_] => matches!(result, Err(FileError::Other(message)) if message.contains("denied")),
            _ => false,
        };
        let valid_names = paths.iter().all(|path| {
            path.parent() == Some(std::env::temp_dir().as_path())
                && path.file_name().unwrap().to_str().unwrap().starts_with("cctao-probe-")
        });
        if paths.len() != attempts || !correct || !valid_names {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
