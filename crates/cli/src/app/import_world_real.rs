use super::git_toplevel::git_toplevel;
use super::import_world::ImportWorld;
use super::real_ports::real_ports;
use std::path::{Path, PathBuf};

impl<'a> ImportWorld<'a> {
    pub(crate) fn real(home: Option<PathBuf>, clock: &'a dyn ports::Clock) -> ImportWorld<'a> {
        let ports = real_ports();
        ImportWorld {
            files: &host::Disk,
            toplevel: Box::leak(Box::new(move |dir: &Path| git_toplevel(ports.repo, dir))),
            home,
            now: Box::leak(Box::new(move || clock.wall_secs())),
            settings_verdict: Box::leak(Box::new(move |settings: &Path| {
                engines::ruff::ruff_settings_verdict(settings, ports)
            })),
        }
    }
}
