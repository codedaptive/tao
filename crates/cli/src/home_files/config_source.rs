use ccutillib::config_file::ConfigFile;

#[derive(Debug)]
pub(crate) enum ConfigSource {
    Missing,
    Canonical(ConfigFile),
    Legacy,
}
