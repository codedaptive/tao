// codechi:test zit
use crate::link_head_entries::link_head_entries;
use crate::types::Stop;
use std::fs;
use std::path::PathBuf;

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str, ignored: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("engines-links-{}-{name}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root.canonicalize().unwrap());
    let head = fixture.0.join("head");
    fs::create_dir(&head).unwrap();
    git_support::git(&head, &["init", "-q"], b"");
    fs::write(head.join(".gitignore"), ignored).unwrap();
    fixture
}

#[test]
fn an_ignored_listing_failure_stops_linking() {
    let root = fixture("broken-index", "ignored.dat\n");
    let head = root.0.join("head");
    let copy = root.0.join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(head.join("ignored.dat"), "original").unwrap();
    fs::write(head.join(".git/index"), "broken").unwrap();
    let mut links = Vec::new();
    assert_eq!(link_head_entries(&head, &copy, &mut links, crate::disk_ports::disk_ports()), Err(Stop::Failed {
        code: Some(128), stderr: "fatal: .git/index: index file smaller than expected".into(),
    }));
    assert!(links.is_empty());
    assert!(!copy.join("ignored.dat").exists());
}

#[test]
fn an_ignored_lockfile_is_independent_of_the_head() {
    let root = fixture("lock", "Cargo.lock\n");
    let head = root.0.join("head");
    let copy = root.0.join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(head.join("Cargo.lock"), "original").unwrap();
    let mut links = Vec::new();
    link_head_entries(&head, &copy, &mut links, crate::disk_ports::disk_ports()).unwrap();
    assert!(links.is_empty());
    assert_eq!(fs::read(copy.join("Cargo.lock")).unwrap(), b"original");
    fs::write(copy.join("Cargo.lock"), "rewritten").unwrap();
    assert_eq!(fs::read(head.join("Cargo.lock")).unwrap(), b"original");
}

#[test]
fn a_blocked_destination_stops_copying_or_linking() {
    for (entry, operation) in [("Cargo.lock", "copy"), ("ignored.dat", "link")] {
        let root = fixture(operation, entry);
        let head = root.0.join("head");
        let copy = root.0.join("copy");
        fs::write(&copy, "blocked").unwrap();
        fs::write(head.join(entry), "original").unwrap();
        let mut links = Vec::new();
        let result = link_head_entries(&head, &copy, &mut links, crate::disk_ports::disk_ports());
        assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
            if stderr.contains(&format!("{operation} {entry}"))), "{entry}: {result:?}");
        assert!(links.is_empty(), "{entry}");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_base_directory_is_occupied() {
    use std::os::unix::fs::PermissionsExt;
    let root = fixture("occupied", "cache/\n");
    let head = root.0.join("head");
    let copy = root.0.join("copy");
    let cache = copy.join("cache");
    fs::create_dir(head.join("cache")).unwrap();
    fs::write(head.join("cache/item"), "head").unwrap();
    fs::create_dir_all(&cache).unwrap();
    let mut links = Vec::new();
    link_head_entries(&head, &copy, &mut links, crate::disk_ports::disk_ports()).unwrap();
    assert_eq!(links, [cache.clone()]);
    fs::remove_file(&cache).unwrap();
    fs::create_dir(&cache).unwrap();
    fs::set_permissions(&cache, fs::Permissions::from_mode(0o000)).unwrap();
    links.clear();
    let result = link_head_entries(&head, &copy, &mut links, crate::disk_ports::disk_ports());
    fs::set_permissions(&cache, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(result, Ok(()));
    assert!(links.is_empty());
    assert!(!cache.is_symlink());
}
