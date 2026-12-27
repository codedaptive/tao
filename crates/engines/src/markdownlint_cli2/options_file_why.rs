use program_path::joined_parts;
use std::path::{Path, PathBuf};

const OPTIONS_NAMES: [&str; 4] =
    [".markdownlint-cli2.jsonc", ".markdownlint-cli2.yaml", ".markdownlint-cli2.cjs", ".markdownlint-cli2.mjs"];

pub(crate) fn options_file_why(folder: &Path, files: &[PathBuf], is_file: &dyn Fn(&Path) -> bool) -> Option<String> {
    let in_folder = |dir: &Path| OPTIONS_NAMES.iter().map(|name| dir.join(name)).find(|path| is_file(&folder.join(path)));
    let found = in_folder(Path::new("")).or_else(|| files.iter().find_map(|file| {
        let native = file.to_str().map(|text| joined_parts(Path::new(""), text));
        let folders: Vec<_> = native.as_deref().unwrap_or(file).ancestors().skip(1)
            .filter(|dir| !dir.as_os_str().is_empty()).collect();
        folders.into_iter().rev().find_map(in_folder)
    }))?;
    Some(format!(
        "markdownlint-cli2 options file {} would override cctao's run (fixing files, ignoring files, inline config, \
         output): remove it; exceptions go in the rule file",
        found.display()
    ))
}
