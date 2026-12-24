use super::place::Place;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn fresh_root(label: &str) -> (Place, PathBuf) {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("repo-git-{label}-{}-{nonce}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let place = Place(path);
    let root = program_path::strip_verbatim_disk(&place.0.canonicalize().unwrap());
    fs::write(root.join("empty-config"), b"").unwrap();
    (place, root)
}
