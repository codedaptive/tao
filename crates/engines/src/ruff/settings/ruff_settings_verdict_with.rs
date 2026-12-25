use super::SettingsVerdict;
use crate::host::Host;
use crate::ran::ran;
use crate::stop_text::stop_text;
use ports::Cmd;
use program_path::strip_verbatim_disk;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_settings_verdict_with(settings: &Path, host: &Host) -> SettingsVerdict {
    let mut config = OsString::from("--config=");
    config.push(strip_verbatim_disk(settings));
    let folder = rules::RuleFile::folder_of(settings);
    let cmd = Cmd {
        args: vec!["check".into(), "--show-settings".into(), "--no-cache".into(), config, ".".into()],
        cwd: Some(PathBuf::from(folder)),
        ..Cmd::new("ruff")
    };
    match ran(&cmd, host) {
        Ok(output) if output.code == Some(0) => SettingsVerdict::Accepted,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let why = if stderr.is_empty() {
                String::from_utf8_lossy(&output.stdout).trim().to_string()
            } else {
                stderr
            };
            SettingsVerdict::Rejected(why)
        }
        Err(stop) => SettingsVerdict::NotRun(stop_text(stop)),
    }
}
