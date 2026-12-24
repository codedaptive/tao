// codechi:test zit
use crate::home_files::same_file;
use std::fs;
use std::path::PathBuf;

struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("cctao-same-file-windows-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn same_file_accepts_distinct_regular_files_on_windows() {
    let home = Home::new();
    let first = home.0.join("first");
    let second = home.0.join("second");
    fs::write(&first, b"same").unwrap();
    fs::write(&second, b"same").unwrap();
    let looked_first = fs::symlink_metadata(first).unwrap();
    let opened_second = fs::File::open(second).unwrap().metadata().unwrap();
    assert!(same_file(&looked_first, &opened_second));
}
