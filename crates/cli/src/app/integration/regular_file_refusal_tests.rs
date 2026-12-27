// codechi:test zit
use super::super::regular_file_refusal::regular_file_refusal;
use super::home::Home;
use std::fs;

#[test]
fn refusal_names_the_obstruction() {
    let home = Home::new();
    fs::write(home.0.join("plain"), b"").unwrap();
    for (name, refused) in [("missing", false), ("plain", false), (".", true), #[cfg(unix)] ("plain/child", true)] {
        let path = home.0.join(name);
        let why = regular_file_refusal(&host::Disk, &path);
        assert_eq!(why.is_some(), refused, "{name}");
        if let Some(why) = why {
            assert!(why.contains(&path.display().to_string()), "{name}: {why}");
        }
    }
}

#[cfg(windows)]
#[test]
fn refusal_names_a_directory_junction_as_a_reparse_point() {
    use std::path::{Path, PathBuf};
    let home = Home::new();
    let target = home.0.join("target");
    let link = home.0.join("junction");
    fs::create_dir(&target).unwrap();
    let native = |path: &Path| path.components().collect::<PathBuf>().into_os_string();
    let args = vec!["/C".into(), "mklink".into(), "/J".into(), native(&link), native(&target)];
    let made = procio::run(
        &procio::Cmd { args, ..procio::Cmd::new("cmd") },
        &host::SystemClock::new(),
    ).unwrap();
    assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
    assert_eq!(regular_file_refusal(&host::Disk, &link), Some(format!("{} is a reparse point", link.display())));
}
