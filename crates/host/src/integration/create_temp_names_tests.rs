// codechi:test zit
use crate::create_temp::create_temp;
use crate::temp_entry::TempEntry;
use ports::FileError;
use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

struct RecordingEntry(RefCell<Vec<PathBuf>>);

impl TempEntry for RecordingEntry {
    fn create(&self, path: &Path) -> io::Result<()> {
        self.0.borrow_mut().push(path.to_path_buf());
        Ok(())
    }
}

#[test]
fn create_temp_refuses_a_separator_before_creating() {
    for (stem, ext) in [("a/../b", None), ("base", Some("x/y"))] {
        let entry = RecordingEntry(RefCell::new(Vec::new()));
        assert_eq!(create_temp(stem, ext, &entry), Err(FileError::Outside), "{stem}");
        assert!(entry.0.into_inner().is_empty(), "{stem}");
    }
}
