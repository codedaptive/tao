use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn known_advisory(db: &Path, id: &str, files: &dyn Files) -> bool {
    let file = format!("{id}.md");
    ["crates", "rust"].into_iter().any(|collection| {
        let dir = db.join(collection);
        let Ok(entries) = files.list(&dir) else { return false };
        entries.into_iter().any(|entry| {
            files.read_info(&dir.join(entry.name).join(&file)).is_ok_and(|info| info.kind == FileKind::File)
        })
    })
}
