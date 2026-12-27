// codechi:test zit
use super::super::append_telemetry_line;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-telemetry-line-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn append_telemetry_line_rotates_at_supplied_bound() {
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/telemetry");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("root.jsonl"), "old\n").unwrap();
    append_telemetry_line(&host::Disk, Some(&home.0), "root", "new", 7, &crate::refusal_overrides::RefusalOverrides::default());
    assert_eq!(std::fs::read_to_string(folder.join("root.jsonl.1")).unwrap(), "old\n", "supplied_bound");
    assert_eq!(std::fs::read_to_string(folder.join("root.jsonl")).unwrap(), "new\n", "supplied_bound");
}
