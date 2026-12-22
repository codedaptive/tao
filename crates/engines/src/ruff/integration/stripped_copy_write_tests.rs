// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::{project_settings_of, StrippedCopy};
use std::io;
use std::path::Path;

#[test]
fn stripped_copy_write_preserves_the_read_error_for_extended_settings() {
    let settings = project_settings_of(Path::new("ruff.toml"), &|path| {
        Ok(if path == Path::new("ruff.toml") { "extend = 'base.toml'" } else { "" }.to_string())
    }).unwrap();
    let read = |path: &Path| {
        if path == Path::new("base.toml") {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
        }
        Ok("extend = 'base.toml'".to_string())
    };
    let error = StrippedCopy::write(&settings, &read).err().unwrap();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error.to_string(), "cannot read the ruff settings base.toml: denied");
}

#[test]
fn stripped_copy_write_links_the_copies_and_removes_them_on_drop() {
    let root = TempDir::write("stripped-chain", "ruff.toml",
        "extend = 'cfg/base.toml'\n[lint]\nignore = ['E711']\n").unwrap();
    let cfg = root.path.join("cfg");
    std::fs::create_dir(&cfg).unwrap();
    let base = cfg.join("base.toml");
    std::fs::write(&base, "line-length = 88\n[lint]\nignore = ['F401']\n").unwrap();
    let read = |path: &std::path::Path| std::fs::read_to_string(path);
    let settings = project_settings_of(&root.path.join("ruff.toml"), &read).unwrap();
    let copy = StrippedCopy::write(&settings, &read).unwrap();
    let folder = copy.path.parent().unwrap().to_path_buf();
    let first: toml::Table = toml::from_str(&std::fs::read_to_string(&copy.path).unwrap()).unwrap();
    let second_path = folder.join("1-ruff.toml");
    let second: toml::Table = toml::from_str(&std::fs::read_to_string(&second_path).unwrap()).unwrap();
    assert_eq!(copy.path, folder.join("0-ruff.toml"));
    assert_eq!(first.get("extend").and_then(toml::Value::as_str), second_path.to_str());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    assert!(first["lint"].get("ignore").is_none());
    assert!(second["lint"].get("ignore").is_none());
    assert_eq!(second["line-length"].as_integer(), Some(88));
    drop(copy);
    assert!(!folder.exists());
    std::fs::remove_file(base).unwrap();
    std::fs::remove_dir(cfg).unwrap();
}
