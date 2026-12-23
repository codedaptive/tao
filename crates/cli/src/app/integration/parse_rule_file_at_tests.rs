// codechi:test zit
use super::home::Home;
use crate::app::parse_rule_file_at::parse_rule_file_at;
use std::fs;

#[cfg(unix)]
struct RestorePermissions(std::path::PathBuf, fs::Permissions);

#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, self.1.clone()).unwrap();
    }
}

#[test]
fn parse_rule_file_at_disk_rows() {
    for (name, reason) in [
        ("missing", "no such file or folder"),
        ("invalid utf8", "not UTF-8 text"),
        ("directory", "not a regular file"),
        #[cfg(unix)]
        ("permission denied", "Permission denied (os error 13)"),
    ] {
        let home = Home::new();
        let path = home.0.join("tao.toml");
        match name {
            "invalid utf8" => fs::write(&path, [0xff, 0xfe]).unwrap(),
            "directory" => fs::create_dir(&path).unwrap(),
            #[cfg(unix)]
            "permission denied" => fs::write(&path, b"version = 1\n").unwrap(),
            _ => {}
        }
        #[cfg(unix)]
        let _restore = if name == "permission denied" {
            use std::os::unix::fs::PermissionsExt;
            let original = fs::metadata(&path).unwrap().permissions();
            let guard = RestorePermissions(path.clone(), original);
            fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::read(&path).is_err(), "permission denied: the row needs a user that chmod 0o000 locks out (not root)");
            Some(guard)
        } else {
            None
        };
        let problems = parse_rule_file_at(&host::Disk, &path).unwrap_err();
        assert_eq!(problems.len(), 1, "{name}");
        assert_eq!(problems[0].line, 0, "{name}");
        assert_eq!(problems[0].col, 0, "{name}");
        assert_eq!(problems[0].what, format!("cannot read {}: {reason}", path.display()), "{name}");
        assert_eq!(problems[0].fix, "Pass the path of a readable tao.toml.", "{name}");
    }
}
