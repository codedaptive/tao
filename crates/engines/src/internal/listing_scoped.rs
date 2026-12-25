use crate::ProbeMemo;
use std::collections::HashMap;

pub(crate) fn listing_scoped<T>(memo: &ProbeMemo, run: impl FnOnce() -> T) -> T {
    let set = |slot| *memo.listed.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = slot;
    set(Some(HashMap::new()));
    let value = run();
    set(None);
    value
}
