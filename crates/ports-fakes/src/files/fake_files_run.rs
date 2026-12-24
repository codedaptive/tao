use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::FileError;

impl FakeFiles {
    pub(super) fn run<T>(
        &self,
        op: FilesOp,
        body: impl FnOnce() -> Result<T, FileError>,
    ) -> Result<T, FileError> {
        let depth = self.depth.get();
        self.depth.set(depth + 1);
        let result = if depth == 0 { self.outer_call(op, body) } else { body() };
        self.depth.set(depth);
        result
    }

    fn outer_call<T>(
        &self,
        op: FilesOp,
        body: impl FnOnce() -> Result<T, FileError>,
    ) -> Result<T, FileError> {
        let n = {
            let mut calls = self.calls.borrow_mut();
            let count = calls.entry(op).or_default();
            *count += 1;
            *count
        };
        let result = if let Some((_, _, error)) = self.failing.iter().find(|&&(o, i, _)| (o, i) == (op, n)) {
            Err(error.clone())
        } else if let Some((_, _, k)) = self.short_writes.iter().find(|&&(o, i, _)| (o, i) == (op, n)) {
            Err(FileError::Other(format!("short write after {k} bytes")))
        } else if op == FilesOp::Append {
            return body();
        } else {
            body()
        };
        self.apply_changes(op, n);
        result
    }

    pub(super) fn apply_changes(&self, op: FilesOp, n: u64) {
        for (operation, call, path, entry) in &self.changes {
            if (*operation, *call) != (op, n) {
                continue;
            }
            self.forget_entry(path);
            let mut tree = self.tree.borrow_mut();
            let mut nodes = self.nodes.borrow_mut();
            if let Some(entry) = entry {
                for parent in path.ancestors().skip(1) {
                    tree.entry(parent.to_owned()).or_insert(ScenarioEntry::Folder);
                }
                nodes.remove(path);
                tree.insert(path.clone(), entry.clone());
            } else {
                tree.retain(|key, _| !key.starts_with(path));
                nodes.retain(|key, _| !key.starts_with(path));
            }
        }
    }
}
