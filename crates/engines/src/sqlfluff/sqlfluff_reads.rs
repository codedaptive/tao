use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use program_path::joined_parts;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const NAMES: [&str; 5] = ["setup.cfg", "tox.ini", "pep8.ini", ".sqlfluff", "pyproject.toml"];

pub(crate) fn sqlfluff_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let configs = |dir: &Path| NAMES.map(|name| dir.join(name));
    let mut reads: Vec<_> = configs(&at.top.join(".config").join("sqlfluff")).into_iter()
        .filter(|path| config_there(path, at.fs)).collect();
    #[cfg(any(target_os = "macos", windows))]
    if reads.is_empty() {
        #[cfg(target_os = "macos")]
        reads.extend(configs(&at.top.join("Library").join("Application Support").join("sqlfluff")));
        #[cfg(windows)]
        if let Some(local) = (at.env)(crate::var_names::LOCALAPPDATA) {
            reads.extend(configs(&crate::joined_unless_rooted::joined_unless_rooted(at.folder, &local).join("sqlfluff").join("sqlfluff")));
        }
    }
    let mut dirs: BTreeSet<_> = at.folder.ancestors().take_while(|dir| dir.starts_with(at.top)).map(Path::to_path_buf).collect();
    for file in at.files {
        let path = joined_parts(at.folder, file.as_str());
        for dir in path.ancestors().skip(1).take_while(|dir| dir.starts_with(at.top)) {
            if !dirs.insert(dir.to_path_buf()) {
                break;
            }
        }
    }
    held_reads(reads.into_iter().chain(dirs.iter().flat_map(|dir| configs(dir))), at.fs)
}
