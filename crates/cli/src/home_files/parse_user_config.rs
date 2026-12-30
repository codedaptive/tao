use super::{validate_user_config, UserConfig};

pub(crate) fn parse_user_config(text: &str) -> Result<UserConfig, String> {
    let table = text
        .parse::<toml::Table>()
        .map_err(|error| error.to_string().lines().next().unwrap_or_default().to_string())?;
    validate_user_config(&table)
}
