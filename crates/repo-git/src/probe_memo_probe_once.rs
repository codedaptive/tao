use crate::probe_memo::ProbeMemo;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

impl ProbeMemo {
    pub(crate) fn probe_once<E>(
        &self,
        dir: &Path,
        id: &str,
        top: impl FnOnce() -> Result<PathBuf, E>,
        probe: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        if !ccvcslib_text::is_full_revision_id(id) {
            return probe();
        }
        let cached = self.tops.lock().unwrap_or_else(PoisonError::into_inner).get(dir).cloned();
        let root = match cached {
            Some(root) => root,
            None => {
                let Ok(root) = top() else { return probe() };
                self.tops.lock().unwrap_or_else(PoisonError::into_inner).insert(dir.to_owned(), root.clone());
                root
            }
        };
        let key = (root, id.to_owned());
        if self.probed.lock().unwrap_or_else(PoisonError::into_inner).contains(&key) {
            return Ok(());
        }
        probe()?;
        self.probed.lock().unwrap_or_else(PoisonError::into_inner).insert(key);
        Ok(())
    }
}
