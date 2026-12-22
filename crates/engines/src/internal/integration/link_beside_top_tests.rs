// codechi:test zit
use crate::link_beside_top::link_beside_top;
use crate::types::Stop;
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("engines-beside-link-{}-{name}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let fixture = Self(root.canonicalize().unwrap());
        fs::create_dir_all(fixture.0.join("a/repo")).unwrap();
        fs::create_dir_all(fixture.0.join("b/copy")).unwrap();
        fixture
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(self.0.join("a"), fs::Permissions::from_mode(0o700));
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_blocked_sibling_keeps_prior_links() {
    let fixture = Fixture::new("blocked");
    fs::write(fixture.0.join("a/cat"), "cat").unwrap();
    fs::create_dir(fixture.0.join("a/dep")).unwrap();
    fs::write(fixture.0.join("a/dep/item"), "head").unwrap();
    fs::create_dir(fixture.0.join("b/dep")).unwrap();
    fs::write(fixture.0.join("b/dep/item"), "kept").unwrap();
    let mut links = Vec::new();
    let result = link_beside_top(&fixture.0.join("a/repo"), &fixture.0.join("b/copy"), &mut links, crate::disk_ports::disk_ports().files);
    assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
        if stderr.starts_with("cannot link dep into the base copy: ")), "{result:?}");
    assert_eq!(links, [fixture.0.join("b/cat")]);
    assert_eq!(fs::read(fixture.0.join("b/dep/item")).unwrap(), b"kept");
}

#[test]
fn a_top_without_a_parent_needs_no_links() {
    let fixture = Fixture::new("root");
    let mut links = Vec::new();
    let result = link_beside_top(Path::new("/"), &fixture.0.join("b/copy"), &mut links, crate::disk_ports::disk_ports().files);
    assert_eq!(result, Ok(()));
    assert!(links.is_empty());
}

#[cfg(unix)]
#[test]
fn an_unlistable_parent_stops_linking() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new("unlistable");
    fs::create_dir(fixture.0.join("a/dep")).unwrap();
    fs::set_permissions(fixture.0.join("a"), fs::Permissions::from_mode(0o300)).unwrap();
    let mut links = Vec::new();
    let result = link_beside_top(&fixture.0.join("a/repo"), &fixture.0.join("b/copy"), &mut links, crate::disk_ports::disk_ports().files);
    fs::set_permissions(fixture.0.join("a"), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
        if stderr.starts_with("cannot list ")), "{result:?}");
    assert!(links.is_empty());
}
