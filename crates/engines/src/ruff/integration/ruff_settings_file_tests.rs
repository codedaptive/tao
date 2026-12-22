// codechi:test zit
//! integration test for ruff_settings_file.rs: on the disk, a `pyproject.toml` without a `[tool.ruff]` table in the folder is not
//! ruff's settings, so the `ruff.toml` at the top is. The tree is a new temporary folder the test removes.

use crate::entry::TempDir;
use crate::ruff::ruff_settings_file;

#[test]
fn a_pyproject_without_ruff_gives_the_top_ruff_toml() {
    let top = TempDir::write("ruff-settings-file", "ruff.toml", "").unwrap();
    let folder = top.path.join("pkg");
    let pyproject = folder.join("pyproject.toml");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(&pyproject, "[tool.other]\na = 1\n").unwrap();
    let found = ruff_settings_file(&folder, &top.path);
    std::fs::remove_file(&pyproject).unwrap();
    std::fs::remove_dir(&folder).unwrap();
    assert_eq!(found, Some(top.path.join("ruff.toml")));
}
