// codechi:test zit
use crate::single_link_bytes::single_link_bytes;
use crate::Disk;
use ports::{FileError, Files};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn single_link_bytes_reads_only_files_with_one_link_after_open() {
    type Row = (&'static str, fn(&Path), Result<Vec<u8>, FileError>);
    let rows: [Row; 4] = [
        ("removed after open", |path| fs::remove_file(path).unwrap(), Err(FileError::Changed)),
        (
            "replaced after open",
            |path| fs::rename(path.with_file_name("other.yml"), path).unwrap(),
            Err(FileError::Changed),
        ),
        (
            "hard linked after open",
            |path| fs::hard_link(path, path.with_file_name("second.yml")).unwrap(),
            Err(FileError::HardLinked),
        ),
        ("unchanged after open", |_| {}, Ok(b"id: names\n".to_vec())),
    ];
    for (name, change, expected) in rows {
        let fixture = Fixture(Disk.make_temp_dir("single-link").unwrap());
        let path = fixture.0.join("names.yml");
        fs::write(&path, b"id: names\n").unwrap();
        fs::write(fixture.0.join("other.yml"), b"id: other\n").unwrap();
        let file = File::open(&path).unwrap();
        change(&path);
        assert_eq!(single_link_bytes(file), expected, "{name}");
    }
}
