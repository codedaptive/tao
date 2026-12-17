// codechi:test zut
use super::ruff_settings_names::RUFF_SETTINGS_NAMES;

#[test]
fn ruff_settings_names_in_ruff_order() {
    assert_eq!(RUFF_SETTINGS_NAMES, [".ruff.toml", "ruff.toml", "pyproject.toml"]);
}
