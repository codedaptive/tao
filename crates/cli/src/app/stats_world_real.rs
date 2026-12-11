//! `StatsWorld::real`: the world wired to the home folder's variable, the system clock and the state folder on disk.
//! No sibling unit test: it wires the real process and disk; covered by app/integration/stats_tests.rs.

use super::now_secs::now_secs;
use super::StatsWorld;
use crate::home_files::read_under_home;
use crate::home_folder::home_folder;

impl StatsWorld<'static> {
    /// The real world: `home_folder`, `now_secs`, and each log read by `read_under_home` from
    /// `.local/state/cctao`, with the same refusals (a link, a file that is not regular) as every read there.
    pub fn real() -> StatsWorld<'static> {
        StatsWorld {
            home: &home_folder,
            now: &now_secs,
            read_log: &|home, name| read_under_home(home, &[".local", "state", "cctao"], name),
        }
    }
}
