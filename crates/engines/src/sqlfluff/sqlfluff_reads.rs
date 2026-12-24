use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const NAMES: [&str; 5] = ["setup.cfg", "tox.ini", "pep8.ini", ".sqlfluff", "pyproject.toml"];

pub(crate) fn sqlfluff_reads(_rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let configs = |dir: &Path| NAMES.map(|name| dir.join(name)).into_iter().filter(|path| regular_text(path, at.fs).is_some());
    let mut reads: Vec<_> = configs(&at.top.join(".config/sqlfluff")).collect();
    #[cfg(any(target_os = "macos", windows))]
    if reads.is_empty() {
        #[cfg(target_os = "macos")]
        reads.extend(configs(&at.top.join("Library/Application Support/sqlfluff")));
        #[cfg(windows)]
        if let Some(local) = (at.env)(crate::var_names::LOCALAPPDATA) {
            reads.extend(configs(&at.folder.join(local).join("sqlfluff/sqlfluff")));
        }
    }
    let mut dirs: BTreeSet<_> = at.folder.ancestors().take_while(|dir| dir.starts_with(at.top)).map(Path::to_path_buf).collect();
    for file in at.files {
        let path = at.folder.join(file.as_str());
        for dir in path.ancestors().skip(1).take_while(|dir| dir.starts_with(at.top)) {
            if !dirs.insert(dir.to_path_buf()) {
                break;
            }
        }
    }
    reads.extend(dirs.iter().flat_map(|dir| configs(dir)));
    reads
}
