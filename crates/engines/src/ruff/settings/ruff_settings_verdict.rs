use crate::EnginePorts;
use super::{ruff_settings_verdict_with, SettingsVerdict};
use crate::check_host::check_host;
use std::path::Path;

pub fn ruff_settings_verdict(settings: &Path, ports: EnginePorts<'_>) -> SettingsVerdict {
    check_host(ports, None, |host| ruff_settings_verdict_with(settings, host))
}
