use crate::yaml::yaml_entries;

pub(crate) fn native_code_why(name: &str, text: &str) -> Option<String> {
    let why = match yaml_entries(text) {
        Err(err) => format!("cannot read {name}: {err}"),
        Ok(entries) if entries.iter().any(|entry| entry.path.first().is_some_and(|key| key == "customLanguages")) => {
            format!("{name} declares customLanguages, which can load native code")
        }
        Ok(_) => return None,
    };
    Some(format!("{why}; cctao does not run ast-grep there"))
}
