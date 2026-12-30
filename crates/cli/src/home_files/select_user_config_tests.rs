// codechi:test zut
use super::select_user_config;
use std::path::Path;

#[test]
fn select_user_config_without_an_absolute_home_selects_nothing() {
    for home in [None, Some(""), Some("relative/home")] {
        assert!(select_user_config(home.map(Path::new)).is_none(), "{home:?}");
    }
}
