use std::ffi::OsString;

const CLI_NAMES: &[&str] =
    &["PATH", "PATHEXT", "CCTAO_SESSION", "CODETEAM_SESSION", "CCTAO_TOKENS_SAVED", "CCTAO_JOBS"];

pub fn env_vars_of(vars: impl IntoIterator<Item = (OsString, OsString)>) -> engines::EnvVars {
    engines::EnvVars(
        vars.into_iter()
            .filter(|(name, _)| {
                engines::READ_NAMES
                    .iter()
                    .chain(CLI_NAMES)
                    .any(|key| engines::env_name_eq(name, key, cfg!(windows)))
                    || engines::READ_PREFIXES
                        .iter()
                        .any(|prefix| engines::env_name_starts_with(name, prefix, cfg!(windows)))
            })
            .collect(),
    )
}
