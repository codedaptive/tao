// codechi:test zit
use super::folder_link::folder_link;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cctao-reparse-home-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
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
fn reparse_folder_is_refused_at_the_look() {
    let home = Home::new();
    let local = home.0.join(".local");
    let target = home.0.join("target");
    fs::create_dir(&local).unwrap();
    fs::create_dir(&target).unwrap();
    let junction = local.join("state");
    folder_link(&target, &junction);

    assert_eq!(
        crate::metadata_refusal::metadata_refusal(&fs::symlink_metadata(&junction).unwrap(), true),
        Some("is a reparse point")
    );
    crate::home_files::append_savings_log(&host::Disk, Some(&home.0), "line", 16 * 1024 * 1024);
    assert_eq!(fs::read_dir(&target).unwrap().count(), 0);

    fs::create_dir(target.join("cctao")).unwrap();
    fs::write(target.join("cctao").join("savings.jsonl"), "secret").unwrap();
    assert_eq!(
        crate::home_files::read_under_home(Some(&home.0), &[".local", "state", "cctao"], "savings.jsonl"),
        None
    );
}
