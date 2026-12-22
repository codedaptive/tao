// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::ruff_settings_file;

#[test]
fn a_pyproject_without_ruff_gives_the_top_ruff_toml() {
    let top = TempDir::write(&host::Disk, "ruff-settings-file", "ruff.toml", "").unwrap();
    let folder = top.path.join("pkg");
    let pyproject = folder.join("pyproject.toml");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(&pyproject, "[tool.other]\na = 1\n").unwrap();
    let found = ruff_settings_file(&folder, &top.path, crate::disk_ports::disk_ports().files);
    std::fs::remove_file(&pyproject).unwrap();
    std::fs::remove_dir(&folder).unwrap();
    assert_eq!(found, Some(top.path.join("ruff.toml")));
}
