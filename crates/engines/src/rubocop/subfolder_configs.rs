use crate::covers::covers;
use rules::{RelPath, Rule};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub(crate) fn subfolder_configs(
    inspected: &[RelPath],
    rule: &Rule,
    only: &[RelPath],
    folder: &Path,
    is_file: &dyn Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let mut dirs = BTreeSet::new();
    for path in inspected.iter().filter(|path| rule.applies(path)) {
        if !only.is_empty() && !only.iter().any(|entry| covers(entry, path)) {
            continue;
        }
        let file = Path::new(path.as_str());
        if !file.components().all(|part| matches!(part, Component::Normal(_))) {
            continue;
        }
        for rel in file.ancestors().skip(1).take_while(|rel| !rel.as_os_str().is_empty()) {
            let dir = program_path::joined_parts(folder, &rel.to_string_lossy());
            if is_file(&dir.join(".rubocop.yml")) {
                dirs.insert(dir);
                break;
            }
        }
    }
    dirs.into_iter().collect()
}
