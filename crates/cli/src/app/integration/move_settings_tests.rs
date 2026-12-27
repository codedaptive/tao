// codechi:test zit
use super::import_restore_tests::{Fixture, PYPROJECT, SETTINGS};
use crate::app::{move_settings::move_settings, plan_import::plan_import};
use engines::ruff::SettingsVerdict;
use rules::RuleFile;
use std::fs;

#[test]
fn conditions_cut_replacement() {
    let f = Fixture::new();
    f.write("pyproject.toml", PYPROJECT);
    let rules = f.project.join("tao.toml");
    let plan = plan_import(&host::Disk, &rules, &RuleFile::new(f.project.clone()), &f.project, &|_| SettingsVerdict::Accepted).unwrap();
    fs::remove_file(&plan.settings).unwrap();
    fs::create_dir(&plan.settings).unwrap();
    let error = move_settings(&host::Disk, &plan).unwrap_err();
    assert!(error.to_string().contains("pyproject.toml"));
    assert!(plan.settings.is_dir() && !plan.old.exists());
}

#[test]
fn failed_moves() {
    for (label, file, text, occupied, token) in [
        ("rename missing", "ruff.toml", SETTINGS, false, "ruff.toml.old"),
        ("cut missing", "pyproject.toml", PYPROJECT, false, "no such file or folder"),
        ("cut occupied", "pyproject.toml", PYPROJECT, true, "pyproject.toml.ruff.old"),
    ] {
        let f = Fixture::new();
        f.write(file, text);
        let rules = f.project.join("tao.toml");
        let plan = plan_import(&host::Disk, &rules, &RuleFile::new(f.project.clone()), &f.project, &|_| SettingsVerdict::Accepted).unwrap();
        if occupied { fs::write(&plan.old, "keep").unwrap(); } else { fs::remove_file(&plan.settings).unwrap(); }
        let error = move_settings(&host::Disk, &plan).unwrap_err();
        assert!(error.to_string().contains(token), "{label}: {error}");
        assert_eq!(fs::read_to_string(&plan.old).ok().as_deref(), occupied.then_some("keep"), "{label}");
    }
}
