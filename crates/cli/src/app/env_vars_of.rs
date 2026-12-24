use std::ffi::OsString;

const CLI_NAMES: &[&str] = &["PATH", "PATHEXT", "CCTAO_SESSION", "CODETEAM_SESSION", "CCTAO_TOKENS_SAVED"];

pub fn env_vars_of(vars: impl IntoIterator<Item = (OsString, OsString)>) -> engines::EnvVars {
    engines::EnvVars(
        vars.into_iter()
            .filter(|(name, _)| {
                let bytes = name.as_encoded_bytes();
                engines::READ_NAMES.iter().chain(CLI_NAMES).any(|key| matches_name(bytes, key))
                    || engines::READ_PREFIXES.iter().any(|prefix| {
                        bytes.get(..prefix.len()).is_some_and(|head| matches_name(head, prefix))
                    })
            })
            .collect(),
    )
}

fn matches_name(bytes: &[u8], key: &str) -> bool {
    if cfg!(windows) {
        bytes.eq_ignore_ascii_case(key.as_bytes())
    } else {
        bytes == key.as_bytes()
    }
}
