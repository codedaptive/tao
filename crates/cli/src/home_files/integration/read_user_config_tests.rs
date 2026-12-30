// codechi:test zit

use crate::home_files::{read_user_config, select_user_config, UserConfig};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Home(pub(super) PathBuf);
impl Home {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-config-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn config(&self, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(".config/cctao/config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

enum Expected {
    Config(UserConfig),
    Why(&'static str),
    SomeWhy,
}

#[test]
fn read_user_config_reads_the_file_under_home_and_never_changes_it() {
    let config = |savings_line, state| Expected::Config(UserConfig { savings_line, state, ..UserConfig::default() });
    let cases: [(&str, Option<&[u8]>, bool, Expected); 7] = [
        ("missing file", None, false, config(None, true)),
        ("savings line off", Some(b"savings_line = false\n"), false, config(Some(false), true)),
        ("state off", Some(b"state = false\n"), false, config(None, false)),
        ("unknown key", Some(b"colour = 1\n"), false, Expected::Why("unknown key `colour`")),
        ("not TOML", Some(b"savings_line = "), false, Expected::SomeWhy),
        ("not UTF-8", Some(b"\xff"), false, Expected::SomeWhy),
        ("folder at config path", None, true, Expected::SomeWhy),
    ];
    for (name, bytes, folder, expected) in cases {
        let home = Home::new();
        if folder {
            std::fs::create_dir_all(home.0.join(".config/cctao/config.toml")).unwrap();
        }
        let path = bytes.map(|bytes| home.config(bytes));
        let read = read_user_config(select_user_config(Some(&home.0)).as_ref());
        match expected {
            Expected::Config(config) => assert_eq!(read, Ok(config), "{name}"),
            Expected::Why(why) => assert_eq!(read, Err(why.to_string()), "{name}"),
            Expected::SomeWhy => {
                let why = read.unwrap_err();
                assert!(!why.trim().is_empty() && !why.contains('\n'), "{name}: {why:?}");
            }
        }
        if let (Some(path), Some(bytes)) = (path, bytes) {
            assert_eq!(std::fs::read(path).unwrap(), bytes, "{name}");
        }
    }
}
