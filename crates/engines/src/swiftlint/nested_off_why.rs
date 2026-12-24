use crate::yaml::{yaml_entries, YamlValue};
use ports::FileError;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub(crate) fn nested_off_why(
    covered: &[PathBuf],
    check: &str,
    folder: &Path,
    read: &dyn Fn(&Path) -> Result<String, FileError>,
) -> Option<String> {
    let dirs: BTreeSet<&Path> = covered
        .iter()
        .filter(|file| file.components().all(|part| matches!(part, Component::Normal(_))))
        .flat_map(|file| file.ancestors().skip(1))
        .filter(|dir| !dir.as_os_str().is_empty())
        .collect();
    dirs.into_iter().find_map(|dir| {
        let config = dir.join(".swiftlint.yml");
        match read(&folder.join(&config)) {
            Ok(text) => off_why(&config, check, &text),
            Err(FileError::NotFound | FileError::NotAFolder | FileError::NotAFile) => None,
            Err(err) => {
                let config = config.display();
                Some(format!("{config}: cctao cannot read it: {err}; exceptions go in the rule file"))
            }
        }
    })
}

fn off_why(config: &Path, check: &str, text: &str) -> Option<String> {
    let config = config.display();
    let entries = match yaml_entries(text) {
        Ok(entries) => entries,
        Err(why) => {
            let why = why.replacen(": ", ": cctao cannot read it: ", 1);
            return Some(format!("{config}: {why}; exceptions go in the rule file"));
        }
    };
    entries.iter().find_map(|entry| {
        let [key] = entry.path.as_slice() else {
            return None;
        };
        let line = entry.line;
        match (key.as_str(), &entry.value) {
            ("disabled_rules", YamlValue::Plain(name) | YamlValue::Quoted(name)) if name == check => Some(format!(
                "{config}: line {line}: `disabled_rules` turns off `{check}`, and swiftlint applies a nested config's \
                 `disabled_rules` even under --only-rule; exceptions go in the rule file"
            )),
            ("child_config" | "parent_config", value) if *value != YamlValue::Null => Some(format!(
                "{config}: line {line}: `{key}` brings in a config cctao does not read, which could turn off \
                 `{check}`; exceptions go in the rule file"
            )),
            _ => None,
        }
    })
}
