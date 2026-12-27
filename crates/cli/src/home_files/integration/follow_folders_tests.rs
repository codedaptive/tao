// codechi:test zit
use super::folder_link::folder_link;
use super::read_user_config_tests::Home;
use crate::home_files::{self, make_folders};
use std::fs;

#[cfg(unix)]
fn file_link(target: &std::path::Path, link: &std::path::Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn file_link(target: &std::path::Path, link: &std::path::Path) {
    std::os::windows::fs::symlink_file(target, link).unwrap();
}

#[test]
fn follow_folders() {
    let mut failed = Vec::new();
    for name in ["make", "missing", "middle link", "middle link (look only)", "link to file (a file reparse point on windows)", "plain file", "dangling (a file reparse point on windows)", "plain file (look only)", "link to file (look only, a file reparse point on windows)", "dangling (look only, a file reparse point on windows)"] {
        let result = std::panic::catch_unwind(|| {
            let home = Home::new();
            let a = home.0.join("a");
            let b = a.join("b");
            let target = home.0.join("target");
            fs::create_dir(&a).unwrap();
            let folders = &["a", "b", "c"];
            match name {
                "missing" => {
                    assert_eq!(home_files::follow_folders(&home.0, folders), Ok(None));
                    assert!(!b.exists());
                    return;
                }
                "middle link" | "middle link (look only)" => {
                    fs::create_dir(&target).unwrap();
                    folder_link(&target, &b);
                    if name == "middle link (look only)" {
                        fs::create_dir(target.join("c")).unwrap();
                        assert_eq!(home_files::follow_folders(&home.0, folders), Ok(Some(target.canonicalize().unwrap().join("c"))));
                        return;
                    }
                }
                "link to file (a file reparse point on windows)" => {
                    fs::write(&target, b"file").unwrap();
                    file_link(&target, &b);
                }
                "plain file" => fs::write(&b, b"file").unwrap(),
                "dangling (a file reparse point on windows)" => file_link(&target, &b),
                "plain file (look only)" => {
                    fs::write(&b, b"file").unwrap();
                    assert_eq!(home_files::follow_folders(&home.0, folders), Err((b, "is not a folder".into())), "{name}");
                    return;
                }
                "link to file (look only, a file reparse point on windows)" => {
                    fs::write(&target, b"file").unwrap();
                    file_link(&target, &b);
                    assert_eq!(home_files::follow_folders(&home.0, folders), Err((b, "is not a folder".into())), "{name}");
                    assert_eq!(fs::read(&target).unwrap(), b"file", "{name}");
                    return;
                }
                "dangling (look only, a file reparse point on windows)" => {
                    file_link(&target, &b);
                    assert_eq!(home_files::follow_folders(&home.0, folders), Err((b, "is a link that reaches nothing".into())), "{name}");
                    assert!(!target.exists(), "{name}");
                    return;
                }
                _ => {}
            }
            let result = make_folders(&home.0, folders);
            match name {
                "make" => { assert_eq!(result, Ok(b.join("c"))); assert!(b.join("c").is_dir()); }
                "middle link" => { let reached = target.canonicalize().unwrap().join("c"); assert_eq!(result, Ok(reached.clone())); assert!(reached.is_dir()); }
                "dangling (a file reparse point on windows)" => { assert_eq!(result, Err((b, "is a link that reaches nothing".into())), "{name}"); assert!(!target.exists(), "{name}"); }
                _ => { assert_eq!(result, Err((b, "is not a folder".into())), "{name}"); assert_eq!(fs::read(&target).unwrap_or_default(), if name == "link to file (a file reparse point on windows)" { b"file".to_vec() } else { vec![] }, "{name}"); }
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
