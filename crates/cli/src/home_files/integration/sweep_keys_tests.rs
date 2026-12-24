// codechi:test zit
use super::folder_link::folder_link;
use super::super::sweep_keys;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-sweep-keys-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn modified(path: &Path) -> u64 {
    std::fs::symlink_metadata(path).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

#[test]
fn sweep_keys_cases() {
    for (name, file, age, remains) in [
        ("non_keys", "x.txt", 11, true),
        ("exact_idle", "x.keys", 10, true),
        ("past_idle", "x.keys", 11, false),
    ] {
        let home = Home::new();
        let folder = home.0.join(".local/state/cctao/sessions");
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(file);
        std::fs::write(&path, "key\n").unwrap();
        sweep_keys(Some(&home.0), "own.keys", modified(&path) + age, 10);
        assert_eq!(path.exists(), remains, "{name}");
    }
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    std::fs::create_dir_all(&folder).unwrap();
    let directory = folder.join("d.keys");
    let target = home.0.join("target");
    let link = folder.join("l.keys");
    std::fs::create_dir(&directory).unwrap();
    std::fs::create_dir(&target).unwrap();
    folder_link(&target, &link);
    let now = modified(&directory).max(modified(&link)) + 11;
    sweep_keys(Some(&home.0), "own.keys", now, 10);
    assert!(directory.is_dir(), "idle_directory");
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "idle_link");
}

#[test]
fn sweep_keys_missing_sessions_folder_leaves_parent_untouched() {
    let home = Home::new();
    let parent = home.0.join(".local/state/cctao");
    std::fs::create_dir_all(&parent).unwrap();
    let bait = parent.join("x.keys");
    std::fs::write(&bait, "key\n").unwrap();
    sweep_keys(Some(&home.0), "own.keys", modified(&bait) + 1000, 10);
    assert!(!parent.join("sessions").exists());
    assert_eq!(std::fs::read_to_string(bait).unwrap(), "key\n");
}

#[test]
fn sweep_keys_refuses_linked_sessions_folder() {
    let home = Home::new();
    let parent = home.0.join(".local/state/cctao");
    std::fs::create_dir_all(&parent).unwrap();
    let target = home.0.join("target");
    std::fs::create_dir(&target).unwrap();
    let path = target.join("x.keys");
    std::fs::write(&path, "key\n").unwrap();
    folder_link(&target, &parent.join("sessions"));
    sweep_keys(Some(&home.0), "own.keys", modified(&path) + 11, 10);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "key\n", "linked_sessions");
}

#[cfg(windows)]
#[test]
fn sweep_keys_continues_after_removal_failure() {
    use std::os::windows::fs::OpenOptionsExt;
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    std::fs::create_dir_all(&folder).unwrap();
    let locked = folder.join("a.keys");
    let other = folder.join("b.keys");
    std::fs::write(&locked, "a\n").unwrap();
    std::fs::write(&other, "b\n").unwrap();
    let now = modified(&locked).max(modified(&other)) + 11;
    let handle = std::fs::OpenOptions::new().read(true).share_mode(0).open(&locked).unwrap();
    sweep_keys(Some(&home.0), "own.keys", now, 10);
    drop(handle);
    assert_eq!(std::fs::read_to_string(locked).unwrap(), "a\n", "locked_store");
    assert!(!other.exists(), "continues_after_failure");
}
