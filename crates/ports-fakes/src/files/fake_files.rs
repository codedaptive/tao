use super::{FilesOp, ScenarioEntry};
use ports::FileError;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub struct FakeFiles {
    pub(super) tree: RefCell<BTreeMap<PathBuf, ScenarioEntry>>,
    pub(super) nodes: RefCell<BTreeMap<PathBuf, PathBuf>>,
    pub(super) unreadable: BTreeSet<PathBuf>,
    pub(super) reparse_points: RefCell<BTreeSet<PathBuf>>,
    pub(super) fifos: RefCell<BTreeSet<PathBuf>>,
    pub(super) temp: PathBuf,
    pub(super) counter: Cell<u64>,
    pub(super) identities: RefCell<BTreeMap<PathBuf, u64>>,
    pub(super) modes: RefCell<BTreeMap<PathBuf, u32>>,
    pub(super) write_new_modes: RefCell<BTreeMap<PathBuf, Option<u32>>>,
    pub(super) next_identity: Cell<u64>,
    pub(super) calls: RefCell<BTreeMap<FilesOp, u64>>,
    pub(super) depth: Cell<u32>,
    pub(super) applied: Cell<Option<(FilesOp, u64)>>,
    pub(super) failing: Vec<(FilesOp, u64, FileError)>,
    pub(super) short_writes: Vec<(FilesOp, u64, usize)>,
    pub(super) changes: Vec<(FilesOp, u64, PathBuf, Option<ScenarioEntry>)>,
}
