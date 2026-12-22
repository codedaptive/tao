use super::{
    applying_configs, check_off_why, json_settings, md_rule_of, options_file_why, yaml_settings, MD_RULES_FROM,
};
use crate::failed::failed;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn config_stop(
    check: &str,
    folder: &Path,
    files: &[PathBuf],
    is_file: &dyn Fn(&Path) -> bool,
    read: &dyn Fn(&Path) -> Result<String, ports::FileError>,
) -> Option<Stop> {
    if let Some(why) = options_file_why(folder, files, is_file) {
        return Some(failed(why));
    }
    let Some(rule) = md_rule_of(check) else {
        let said = format!("{check} is not in cctao's list of markdownlint rules (taken from {MD_RULES_FROM})");
        return Some(Stop::NotListed { said });
    };
    for config in applying_configs(folder, files, is_file) {
        let name = config.display().to_string();
        let reader: fn(&str) -> Result<Vec<(String, bool)>, String> = match config.extension().and_then(|ext| ext.to_str()) {
            Some("json") => json_settings,
            Some("yaml" | "yml") => yaml_settings,
            _ => {
                return Some(failed(format!(
                    "markdownlint config {name}: cctao reads only .markdownlint.json, .yaml and .yml (a stated limit); \
                     give the config in one of those"
                )))
            }
        };
        let text = read(&folder.join(&config)).map_err(|err| err.to_string());
        let settings = match text.and_then(|text| reader(&text)) {
            Ok(settings) => settings,
            Err(err) => return Some(failed(format!("markdownlint config {name} cannot be read: {err}"))),
        };
        if settings.iter().any(|(key, _)| key == "extends") {
            return Some(failed(format!("markdownlint config {name} has `extends`: cctao does not follow it (a stated limit)")));
        }
        if let Some(why) = check_off_why(rule, &name, &settings) {
            return Some(Stop::NotAvailable { why });
        }
    }
    None
}
