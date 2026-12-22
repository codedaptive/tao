use super::ScenarioEntry;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub struct FakeFiles {
    pub(super) tree: RefCell<BTreeMap<PathBuf, ScenarioEntry>>,
    pub(super) nodes: RefCell<BTreeMap<PathBuf, PathBuf>>,
    pub(super) unreadable: BTreeSet<PathBuf>,
    pub(super) fifos: BTreeSet<PathBuf>,
    pub(super) temp: PathBuf,
    pub(super) counter: Cell<u64>,
}
