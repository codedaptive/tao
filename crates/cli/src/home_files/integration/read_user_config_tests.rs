// codechi:test zit
//! Integration test for read_user_config, on a home folder the test made: the config read, the defaults, one-line
//! errors, and the file left as it was.

use crate::home_files::{read_user_config, UserConfig};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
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

/// What a row expects: the config, the exact why, or a one-line why of any words (the parser's or the OS's).
enum Expected {
    Config(UserConfig),
    Why(&'static str),
    SomeWhy,
}

#[test]
fn read_user_config_reads_the_file_under_home_and_never_changes_it() {
    let config = |savings_line, state| Expected::Config(UserConfig { savings_line, state });
    let cases: [(&str, Option<&[u8]>, Expected); 6] = [
        ("missing file", None, config(None, true)),
        ("savings line off", Some(b"savings_line = false\n"), config(Some(false), true)),
        ("state off", Some(b"state = false\n"), config(None, false)),
        ("unknown key", Some(b"colour = 1\n"), Expected::Why("unknown key `colour`")),
        ("not TOML", Some(b"savings_line = "), Expected::SomeWhy),
        ("not UTF-8", Some(b"\xff"), Expected::SomeWhy),
    ];
    for (name, bytes, expected) in cases {
        let home = Home::new();
        let path = bytes.map(|bytes| home.config(bytes));
        let read = read_user_config(Some(&home.0));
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
