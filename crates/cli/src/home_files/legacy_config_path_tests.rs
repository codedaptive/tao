// codechi:test zut
use super::legacy_config_path;
use std::path::Path;

#[test]
fn legacy_config_path_is_dot_config_cctao_config_toml_under_home() {
    for (home, expected) in [
        ("/h", "/h/.config/cctao/config.toml"),
        ("/Users/a b", "/Users/a b/.config/cctao/config.toml"),
    ] {
        assert_eq!(legacy_config_path(Path::new(home)), Path::new(expected), "{home}");
    }
}
