// codechi:test zit
use crate::still_linked_bytes::still_linked_bytes;
use crate::wof_fixture::Fixture;
use crate::Disk;
use ports::{FileError, Files};
use std::fs::{self, File};
use std::path::Path;

#[test]
fn still_linked_bytes_reads_files_with_at_least_one_link_after_open() {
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
            Ok(b"id: names\n".to_vec()),
        ),
        ("unchanged after open", |_| {}, Ok(b"id: names\n".to_vec())),
    ];
    for (name, change, expected) in rows {
        let fixture = Fixture(Disk.make_temp_dir("still-linked").unwrap());
        let path = fixture.0.join("names.yml");
        fs::write(&path, b"id: names\n").unwrap();
        fs::write(fixture.0.join("other.yml"), b"id: other\n").unwrap();
        let file = File::open(&path).unwrap();
        change(&path);
        assert_eq!(still_linked_bytes(file), expected, "{name}");
    }
}
