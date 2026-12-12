use std::path::Path;

pub(super) fn cargo_root_with(folder: &Path, exists: impl Fn(&Path) -> bool) -> Option<&Path> {
    folder.ancestors().find(|dir| exists(&dir.join("Cargo.toml")))
}
