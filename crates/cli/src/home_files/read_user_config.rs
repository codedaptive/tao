use super::{parse_user_config, validate_user_config, ConfigSelection, ConfigSource, UserConfig};

pub(crate) fn read_user_config(selection: Option<&ConfigSelection>) -> Result<UserConfig, String> {
    let Some(selected) = selection else {
        return Ok(UserConfig::default());
    };
    match selected.source.as_ref().map_err(String::clone)? {
        ConfigSource::Missing => Ok(UserConfig::default()),
        ConfigSource::Canonical(file) => {
            let table = file
                .read::<toml::Table>()
                .map_err(|error| error.to_string().lines().next().unwrap_or_default().to_string())?
                .ok_or("the selected file is gone")?;
            validate_user_config(&table)
        }
        ConfigSource::Legacy => {
            let bytes = std::fs::read(&selected.path).map_err(|error| error.to_string())?;
            parse_user_config(&String::from_utf8(bytes).map_err(|error| error.to_string())?)
        }
    }
}
