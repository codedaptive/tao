use crate::probe_memo::ProbeMemo;
use std::sync::PoisonError;

impl ProbeMemo {
    pub(crate) fn forget_tops(&self) {
        self.tops.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
