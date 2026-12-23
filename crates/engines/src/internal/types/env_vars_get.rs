use super::EnvVars;
use std::ffi::OsStr;

impl EnvVars {
    pub fn get(&self, name: &str) -> Option<&OsStr> {
        let same = |key: &OsStr| if cfg!(windows) { key.eq_ignore_ascii_case(name) } else { key == name };
        self.0.iter().find(|(key, _)| same(key)).map(|(_, value)| value.as_os_str())
    }
}
