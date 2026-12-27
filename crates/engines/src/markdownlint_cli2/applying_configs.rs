use program_path::joined_parts;
use std::path::{Path, PathBuf};

const CONFIG_NAMES: [&str; 6] = [
    ".markdownlint.jsonc",
    ".markdownlint.json",
    ".markdownlint.yaml",
    ".markdownlint.yml",
    ".markdownlint.cjs",
    ".markdownlint.mjs",
];

pub(crate) fn applying_configs(folder: &Path, files: &[PathBuf], is_file: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut configs: Vec<PathBuf> = Vec::new();
    for file in files {
        let native = file.to_str().map(|text| joined_parts(Path::new(""), text));
        let nearest = native.as_deref().unwrap_or(file)
            .ancestors()
            .skip(1)
            .find_map(|dir| CONFIG_NAMES.iter().map(|name| dir.join(name)).find(|path| is_file(&folder.join(path))));
        if let Some(config) = nearest.filter(|config| !configs.contains(config)) {
            configs.push(config);
        }
    }
    configs
}
