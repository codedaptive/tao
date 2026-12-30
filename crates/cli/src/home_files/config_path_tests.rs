// codechi:test zut
use super::config_path;
use std::path::Path;

#[test]
fn config_path_is_dot_code_chi_cctao_toml_under_home() {
    for (home, expected) in [
        ("/h", "/h/.code-chi/cctao.toml"),
        ("/Users/a b", "/Users/a b/.code-chi/cctao.toml"),
    ] {
        assert_eq!(config_path(Path::new(home)).path(), Path::new(expected), "{home}");
    }
}
