// codechi:test zit
use super::folder_link::folder_link;
use super::read_user_config_tests::Home;
use crate::home_files::follow_file as subject;
use std::fs;

#[test]
fn follow_file() {
    let mut cases = vec!["missing", "file", "folder", "folder link"];
    #[cfg(unix)]
    cases.extend(["file link", "dangling"]);
    for name in cases {
        let home = Home::new();
        let path = home.0.join("entry");
        let target = home.0.join("target");
        match name {
            "file" => fs::write(&path, b"contents").unwrap(),
            "folder" => fs::create_dir(&path).unwrap(),
            "folder link" => { fs::create_dir(&target).unwrap(); folder_link(&target, &path); }
            #[cfg(unix)]
            "file link" => { fs::write(&target, b"contents").unwrap(); std::os::unix::fs::symlink(&target, &path).unwrap(); }
            #[cfg(unix)]
            "dangling" => std::os::unix::fs::symlink(&target, &path).unwrap(),
            _ => {}
        }
        let expected = match name {
            "missing" | "file" => Ok(path.clone()),
            "file link" => Ok(target.canonicalize().unwrap()),
            "dangling" => Err("is a link that reaches nothing".to_string()),
            _ => Err("is not a file".to_string()),
        };
        assert_eq!(subject(&path), expected, "{name}");
    }
}
