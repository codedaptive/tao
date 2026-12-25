use super::{EnvVars, env_name_eq};
use std::ffi::OsStr;

impl EnvVars {
    pub fn get(&self, name: &str) -> Option<&OsStr> {
        self.0.iter().find(|(key, _)| env_name_eq(key, name, cfg!(windows))).map(|(_, value)| value.as_os_str())
    }
}
