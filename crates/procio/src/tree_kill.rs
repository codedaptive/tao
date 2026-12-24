use crate::tree::Tree;
use ports::Clock;

impl Tree<'_> {
    #[cfg(unix)]
    pub(crate) fn kill(&self, clock: &impl Clock) {
        if let Some(pgid) = self.pgid {
            self.os.kill_group(pgid, &clock);
        }
    }

    #[cfg(windows)]
    pub(crate) fn kill(&self, _clock: &impl Clock) {
        let _ = self.os.terminate(&self.job);
    }
}
