use crate::config_missing::config_missing;
use crate::unreadable_why::unreadable_why;
use crate::yaml::{yaml_entries, YamlValue};
use ports::FileError;
use rules::RelPath;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub(crate) fn nested_off_why(
    covered: &[PathBuf],
    check: &str,
    folder: &Path,
    read: &dyn Fn(&Path) -> Result<String, FileError>,
) -> Result<Vec<(RelPath, String)>, String> {
    let dirs: BTreeSet<&Path> = covered
        .iter()
        .filter(|file| file.components().all(|part| matches!(part, Component::Normal(_))))
        .flat_map(|file| file.ancestors().skip(1))
        .filter(|dir| !dir.as_os_str().is_empty())
        .collect();
    let mut uncertain = Vec::new();
    for dir in dirs {
        let config = dir.join(".swiftlint.yml");
        let shown = RelPath::from_path(&config);
        let text = match read(&folder.join(&config)) {
            Ok(text) => text,
            Err(err) if config_missing(&err) => continue,
            Err(err) => return Err(unreadable_why(Path::new(shown.as_str()), &err)),
        };
        let names = other_disabled(shown.as_str(), check, &text)?;
        if names.is_empty() {
            continue;
        }
        let why = format!(
            "disables {}; cctao cannot tell whether one is another name SwiftLint accepts for {check}, so files under \
             {} may not be checked for it",
            names.join(", "),
            RelPath::from_path(dir).as_str()
        );
        uncertain.push((shown, why));
    }
    Ok(uncertain)
}

fn other_disabled(config: &str, check: &str, text: &str) -> Result<Vec<String>, String> {
    let entries = yaml_entries(text).map_err(|why| {
        let why = why.replacen(": ", ": cctao cannot read it: ", 1);
        format!("{config}: {why}; exceptions go in the rule file")
    })?;
    let mut names = Vec::new();
    for entry in entries {
        let [key] = entry.path.as_slice() else {
            continue;
        };
        let line = entry.line;
        match (key.as_str(), entry.value) {
            ("disabled_rules", YamlValue::Plain(name) | YamlValue::Quoted(name)) if name == check => {
                return Err(format!(
                    "{config}: line {line}: `disabled_rules` turns off `{check}`, and swiftlint applies a nested \
                     config's `disabled_rules` even under --only-rule; exceptions go in the rule file"
                ));
            }
            ("disabled_rules", YamlValue::Plain(name) | YamlValue::Quoted(name)) => names.push(name),
            ("child_config" | "parent_config", value) if value != YamlValue::Null => {
                return Err(format!(
                    "{config}: line {line}: `{key}` brings in a config cctao does not read, which could turn off \
                     `{check}`; exceptions go in the rule file"
                ));
            }
            _ => {}
        }
    }
    Ok(names)
}
