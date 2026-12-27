use std::path::{Path, PathBuf};

use crate::cctao_env::cctao_env;
use crate::run_clean::run_clean;
use super::measured_binary::MeasuredBinary;
use super::version_line::version_line;

impl MeasuredBinary {
    pub fn from_env(path: &str, home: &Path) -> MeasuredBinary {
        let binary = match std::env::var_os("CCTAO_PERF_BIN") {
            Some(value) => {
                let file = PathBuf::from(value);
                assert!(
                    file.is_absolute() && file.is_file(),
                    "cannot measure: CCTAO_PERF_BIN must name an absolute path to a cctao binary: {}",
                    file.display()
                );
                file
            }
            None => PathBuf::from(env!("CARGO_BIN_EXE_cctao")),
        };
        std::fs::create_dir(home).expect("cannot measure: create version home");
        let out = run_clean(&binary, &["--version"], home, cctao_env(Some(path), home));
        let stdout = String::from_utf8_lossy(&out.stdout);
        let (version, commit) = version_line(&stdout).filter(|_| out.code == Some(0)).unwrap_or_else(|| {
            panic!(
                "cannot measure: {} --version exited {:?} or gave no version: {stdout}\n{}",
                binary.display(), out.code, String::from_utf8_lossy(&out.stderr)
            )
        });
        MeasuredBinary { path: binary, version, commit }
    }
}
