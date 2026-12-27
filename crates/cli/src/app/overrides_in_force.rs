use crate::home_files::config_path;
use crate::refusal_overrides::RefusalOverrides;
use std::path::Path;

pub(crate) fn overrides_in_force(
    rule_names: Vec<String>,
    rule_path: &Path,
    user: &Result<RefusalOverrides, String>,
    home: Option<&Path>,
) -> Vec<report::OverrideInForce> {
    let entry = |setting, file: &Path| report::OverrideInForce { setting, file: file.display().to_string() };
    let mut entries: Vec<_> = rule_names.into_iter().map(|setting| entry(setting, rule_path)).collect();
    if let (Ok(overrides), Some(home)) = (user, home) {
        let file = config_path(home);
        entries.extend(overrides.in_force().into_iter().map(|setting| entry(setting.to_string(), &file)));
    }
    entries
}
