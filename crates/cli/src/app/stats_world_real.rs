use super::StatsWorld;
use crate::home_files::read_under_home;
use std::path::PathBuf;

impl<'a> StatsWorld<'a> {
    pub fn real(home: Option<PathBuf>, clock: &'a dyn ports::Clock) -> StatsWorld<'a> {
        StatsWorld {
            home: Box::leak(Box::new(move || home.clone())),
            now: Box::leak(Box::new(move || clock.wall_secs())),
            read_log: &|home, name| read_under_home(home, &[".local", "state", "cctao"], name),
        }
    }
}
