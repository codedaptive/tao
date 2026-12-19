use super::ScenarioEntry;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct FakeFiles {
    pub(super) tree: RefCell<BTreeMap<PathBuf, ScenarioEntry>>,
    pub(super) temp: PathBuf,
    pub(super) counter: Cell<u64>,
}
