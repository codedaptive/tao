use std::fs;
use std::path::PathBuf;

pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-{label}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
