// codechi:test zut
//! Unit tests for config_path: the config file's place under a home folder.

use super::config_path;
use std::path::Path;

#[test]
fn config_path_is_dot_config_cctao_config_toml_under_home() {
    for (home, expected) in [
        ("/h", "/h/.config/cctao/config.toml"),
        ("/Users/a b", "/Users/a b/.config/cctao/config.toml"),
    ] {
        assert_eq!(config_path(Path::new(home)), Path::new(expected), "{home}");
    }
}
