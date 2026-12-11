//! `session_counts`: the rules' runs as the savings counts: each run, or once per session.
//! No sibling unit test: it reads the session store and the checked files from the disk, so it is tested through
//! app/integration/run_check_home_tests.rs.

use super::rule_counts::rule_counts;
use super::run_key::run_key;
use crate::home_files::session_keys;
use crate::RuleCount;
use engines::RuleRun;
use rules::RuleFile;
use std::path::Path;

/// `rule_counts` of `runs`, with the keys of the runs counted here that the session's store under `home` does not
/// hold yet. `session` is already picked and plain (`pick_session`). With `recording` off nothing is counted and there
/// are no keys. With no session the store is not read: every run with characters counts and there are no keys.
/// Otherwise the store's keys are the runs counted before in the session (none when it cannot be read), and each run
/// with characters is keyed by `run_key` on its files under `folder`, the rule file's folder, read from the disk: a run
/// already counted in the session counts 0, and a run whose files are not known or cannot be read is counted as new
/// with no key. The caller appends the keys after a report that counts.
pub(crate) fn session_counts(
    runs: &[RuleRun],
    rf: &RuleFile,
    folder: &Path,
    home: Option<&Path>,
    session: Option<&str>,
    recording: bool,
) -> (Vec<RuleCount>, Vec<String>) {
    let seen = session.filter(|_| recording).map(|s| session_keys(home, s));
    rule_counts(runs, rf, recording, seen.as_ref(), &|run| run_key(run, folder, &|path| std::fs::read(path)))
}
