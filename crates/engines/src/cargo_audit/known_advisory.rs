use crate::is_file_at::is_file_at;
use ports::Files;
use std::path::Path;

pub(crate) fn known_advisory(db: &Path, id: &str, files: &dyn Files) -> bool {
    let file = format!("{id}.md");
    ["crates", "rust"].into_iter().any(|collection| {
        let dir = db.join(collection);
        let Ok(entries) = files.list(&dir) else { return false };
        entries.into_iter().any(|entry| is_file_at(files, &dir.join(entry.name).join(&file)).unwrap_or(false))
    })
}
