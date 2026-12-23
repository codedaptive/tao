use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn holds_go(folder: &Path, pattern: &str, files: &dyn Files) -> bool {
    match pattern.strip_suffix("/...") {
        Some(tree) => go_below(&folder.join(tree), true, files),
        None => go_below(&folder.join(pattern), false, files),
    }
}

fn go_below(dir: &Path, deep: bool, files: &dyn Files) -> bool {
    let Ok(entries) = files.list(dir) else { return false };
    entries.into_iter().any(|entry| {
        let name = entry.name.to_string_lossy();
        if name.starts_with(['.', '_']) {
            return false;
        }
        if entry.kind != FileKind::Folder {
            return name.ends_with(".go");
        }
        deep && name != "testdata" && name != "vendor" && go_below(&dir.join(&entry.name), true, files)
    })
}
