use ccutillib::config_file::ConfigFile;
use std::path::Path;

pub(crate) fn config_path(home: &Path) -> ConfigFile {
    ConfigFile::new(home, "cctao").expect("cctao is a portable configuration file stem")
}
