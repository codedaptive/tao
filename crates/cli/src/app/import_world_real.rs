use super::git_toplevel::git_toplevel;
use super::import_world::ImportWorld;
use super::now_secs::now_secs;
use super::real_ports::real_ports;
use crate::home_folder::home_folder;
use std::path::Path;

impl ImportWorld<'static> {
    pub(crate) fn real() -> ImportWorld<'static> {
        let ports = real_ports();
        ImportWorld {
            files: &host::Disk,
            toplevel: &git_toplevel,
            home: home_folder(),
            now: &now_secs,
            settings_verdict: Box::leak(Box::new(move |settings: &Path| {
                engines::ruff::ruff_settings_verdict(settings, ports)
            })),
        }
    }
}
