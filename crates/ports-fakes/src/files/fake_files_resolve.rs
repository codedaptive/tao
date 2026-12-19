use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::{Component, Path, PathBuf};

impl FakeFiles {
    pub(super) fn resolve(&self, path: &Path, follow: bool, remaining: usize) -> Result<PathBuf, FileError> {
        let tree = self.tree.borrow();
        let mut current = PathBuf::new();
        let mut parts = path.components().peekable();
        while let Some(part) = parts.next() {
            match part {
                Component::ParentDir => {
                    current.pop();
                    continue;
                }
                Component::Normal(name) => current.push(name),
                _ => {
                    current.push(part);
                    continue;
                }
            }
            if let Some(ScenarioEntry::Link(target)) = tree.get(&current) {
                if !follow {
                    return Err(FileError::Link);
                }
                let budget = remaining.checked_sub(1).ok_or(FileError::Link)?;
                current.set_file_name(target);
                current.extend(parts);
                return self.resolve(&current, follow, budget);
            }
            match tree.get(&current) {
                None => return Err(FileError::NotFound),
                Some(ScenarioEntry::File(_)) if parts.peek().is_some() => return Err(FileError::NotAFolder),
                _ => {}
            }
        }
        Ok(current)
    }
}
