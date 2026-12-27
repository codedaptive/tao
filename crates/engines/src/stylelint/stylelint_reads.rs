use crate::held_or_why::held_or_why;
use crate::held_reads::held_reads;
use crate::joined_unless_rooted::joined_unless_rooted;
use crate::reads_at::ReadsAt;
use crate::var_names::{APPDATA, HOME, XDG_CONFIG_HOME};
use program_path::joined_parts;
use rules::Rule;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

const PLACES: [&str; 21] = [
    "package.json",
    ".stylelintrc",
    ".stylelintrc.json",
    ".stylelintrc.yaml",
    ".stylelintrc.yml",
    ".stylelintrc.js",
    ".stylelintrc.ts",
    ".stylelintrc.cjs",
    ".stylelintrc.mjs",
    ".config/stylelintrc",
    ".config/stylelintrc.json",
    ".config/stylelintrc.yaml",
    ".config/stylelintrc.yml",
    ".config/stylelintrc.js",
    ".config/stylelintrc.ts",
    ".config/stylelintrc.cjs",
    ".config/stylelintrc.mjs",
    "stylelint.config.js",
    "stylelint.config.ts",
    "stylelint.config.cjs",
    "stylelint.config.mjs",
];
const GLOBAL: [&str; 8] = [
    "config", "config.json", "config.yaml", "config.yml", "config.js", "config.ts", "config.cjs", "config.mjs",
];

pub(crate) fn stylelint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if let Some(config) = &rule.config {
        return held_reads([joined_unless_rooted(at.folder, config)], at.fs);
    }
    let home = (at.env)(HOME).map(PathBuf::from);
    let mut visited = HashSet::new();
    let mut reads = BTreeSet::new();
    for file in at.files {
        for dir in joined_parts(at.folder, file.as_str()).ancestors().skip(1) {
            if !visited.insert(dir.to_path_buf()) {
                break;
            }
            if let Some(config) = config_in(at, dir, &PLACES)? {
                reads.insert(config);
                break;
            }
            if Some(dir) == home.as_deref() || dir.parent().is_none() {
                let global = global_dir(at, home.as_deref()).map(|base| config_in(at, &base, &GLOBAL)).transpose()?;
                reads.extend(global.flatten());
                break;
            }
        }
    }
    Ok(reads.into_iter().collect())
}

fn config_in(at: &ReadsAt, dir: &Path, names: &[&str]) -> Result<Option<PathBuf>, String> {
    for name in names {
        let path = joined_parts(dir, name);
        let Some(text) = held_or_why(&path, at.fs)? else { continue };
        let applies = if *name == "package.json" {
            serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|json| json.get("stylelint").is_some())
        } else {
            !text.trim().is_empty()
        };
        if applies {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

fn global_dir(at: &ReadsAt, home: Option<&Path>) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return Some(home?.join("Library").join("Preferences").join("stylelint"));
    }
    let env = |key| (at.env)(key).filter(|dir| !dir.is_empty()).map(|dir| joined_unless_rooted(at.folder, &dir));
    if cfg!(windows) {
        let base = env(APPDATA).or_else(|| Some(home?.join("AppData").join("Roaming")))?;
        return Some(base.join("stylelint").join("Config"));
    }
    let base = env(XDG_CONFIG_HOME).or_else(|| Some(home?.join(".config")))?;
    Some(base.join("stylelint"))
}
