// codechi:test zit
use host::Disk;
use ports::Files;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_taken_temp_name_is_skipped_on_disk() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let stem = format!("host-collision-{nonce}");
    let pid = std::process::id();
    let temp_dir = std::env::temp_dir();
    let taken = temp_dir.join(format!("cctao-{stem}-{pid}-0"));
    fs::create_dir(&taken).unwrap();
    let taken = Place(taken);

    let created = Place(Disk.make_temp_dir(&stem).unwrap());
    assert_eq!(created.0, temp_dir.join(format!("cctao-{stem}-{pid}-1")));
    assert!(taken.0.is_dir());
    assert!(fs::read_dir(&taken.0).unwrap().next().is_none());
}
