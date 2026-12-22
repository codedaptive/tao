// codechi:test zit
//! Import and restore against test-owned project and home folders.

use super::home::Home;
use crate::app::import_world::ImportWorld;
use crate::app::parse_rule_file_at::parse_rule_file_at;
use crate::app::run_import::run_import;
use crate::args::{ImportArgs, ImportMode};
use engines::ruff::SettingsVerdict;
use rules::Severity;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const SETTINGS: &str = "line-length = 99\n[lint]\nselect = [\"F\", \"E\"]\nignore = [\"F401\"]\n[lint.per-file-ignores]\n\"tests/*.py\" = [\"E501\"]\n";
pub(super) const PYPROJECT: &str = "# before\n[project]\nname = \"sample\"\nversion = \"1.0\"\n\n[tool.ruff]\nline-length = 99\n[tool.ruff.lint]\nselect = [\"F\", \"E\"]\nignore = [\"F401\"]\n[tool.ruff.lint.per-file-ignores]\n\"tests/*.py\" = [\"E501\"]\n\n[tool.other]\nvalue = 7\n";
const CUT: &str = "[tool.ruff]\nline-length = 99\n[tool.ruff.lint]\nselect = [\"F\", \"E\"]\nignore = [\"F401\"]\n[tool.ruff.lint.per-file-ignores]\n\"tests/*.py\" = [\"E501\"]\n\n";
const REMAINDER: &str = "# before\n[project]\nname = \"sample\"\nversion = \"1.0\"\n\n[tool.other]\nvalue = 7\n";

pub(super) struct Fixture {
    root: Home,
    pub(super) home: PathBuf,
    pub(super) project: PathBuf,
}

impl Fixture {
    pub(super) fn new() -> Self {
        let root = Home::new();
        let home = root.0.join("home");
        let project = root.0.join("project");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&project).unwrap();
        fs::write(project.join("tao.toml"), "version = 1\n# keep this comment\n").unwrap();
        Self { root, home, project }
    }

    pub(super) fn write(&self, name: &str, text: &str) {
        let path = self.project.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(super) fn call(&self, mode: ImportMode, rules: Option<&str>) -> (u8, String, String) {
        let toplevel = |_: &Path| Ok(self.project.clone());
        let world = ImportWorld { files: &host::Disk, toplevel: &toplevel, home: Some(self.home.clone()), now: &|| 1_700_000_000, settings_verdict: &|_| SettingsVerdict::Accepted };
        let args = ImportArgs { rules: rules.map(|rules| rules.split('/').collect::<PathBuf>()), mode };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_import(&args, &self.project, &world, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    pub(super) fn record(&self) -> PathBuf { self.home.join(".local/state/cctao/imports.jsonl") }

    fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if fs::symlink_metadata(&path).unwrap().file_type().is_symlink() {
                    files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read_link(&path).unwrap().as_os_str().as_encoded_bytes().to_vec());
                } else if path.is_dir() { visit(root, &path, files); }
                else { files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap()); }
            }
        }
        let mut files = BTreeMap::new();
        visit(&self.root.0, &self.root.0, &mut files);
        files
    }
}

#[test]
fn import_and_restore_settings() {
    for (name, contents, old) in [("ruff.toml", SETTINGS, "ruff.toml.old"), ("pyproject.toml", PYPROJECT, "pyproject.toml.ruff.old")] {
        let f = Fixture::new();
        f.write(name, contents);
        let (code, _, err) = f.call(ImportMode::Import, None);
        assert_eq!(code, 0, "{name}: {err}");
        let rules = fs::read_to_string(f.project.join("tao.toml")).unwrap();
        for token in ["# keep this comment", "ruff-f", "ruff-e"] { assert!(rules.contains(token), "{name}: {rules}"); }
        assert!(f.project.join("tao-ruff.toml").is_file(), "{name}");
        assert_eq!(fs::read_to_string(f.record()).unwrap().lines().count(), 1, "{name}");
        if name == "ruff.toml" {
            assert!(!f.project.join(name).exists());
            assert_eq!(fs::read_to_string(f.project.join(old)).unwrap(), contents);
        } else {
            assert_eq!(fs::read_to_string(f.project.join(name)).unwrap(), REMAINDER);
            assert_eq!(fs::read_to_string(f.project.join(old)).unwrap(), CUT);
        }
        let (code, _, err) = f.call(ImportMode::Restore, None);
        assert_eq!(code, 0, "{name}: {err}");
        assert_eq!(fs::read_to_string(f.project.join(name)).unwrap(), contents);
        assert!(!f.project.join(old).exists());
        assert!(!f.project.join("tao-ruff.toml").exists());
        assert_eq!(fs::read_to_string(f.project.join("tao.toml")).unwrap(), rules);
        assert_eq!(f.call(ImportMode::Restore, None).0, 0, "{name}");
    }
}

#[test]
fn import_refuses_other_settings_the_search_reaches_next() {
    let mut failures = Vec::new();
    for (case, found, other, contents, rules) in [
        ("later sibling", "ruff.toml", "pyproject.toml", PYPROJECT, None),
        ("above", "sub/ruff.toml", "ruff.toml", SETTINGS, Some("sub/tao.toml")),
    ] {
        for mode in [ImportMode::Import, ImportMode::DryRun] {
            let result = std::panic::catch_unwind(|| {
                let f = Fixture::new();
                if let Some(rules) = rules { f.write(rules, "version = 1\n"); }
                f.write(found, SETTINGS);
                f.write(other, contents);
                let before = f.snapshot();
                let (code, _, err) = f.call(mode, rules);
                assert_eq!(code, 2, "{case} {mode:?}: {err}");
                assert!(err.contains(f.project.join(other).to_str().unwrap()), "{case} {mode:?}: {err}");
                assert!(err.contains("remove or merge it, then import again"), "{case} {mode:?}: {err}");
                assert_eq!(f.snapshot(), before, "{case} {mode:?}");
                assert!(!f.record().exists(), "{case} {mode:?}");
            });
            if result.is_err() { failures.push(format!("{case} {mode:?}")); }
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn restore_refuses_settings_made_between_the_folders() {
    let mut failures = Vec::new();
    for (case, between, contents, expected) in [
        ("middle folder", "sub/ruff.toml", SETTINGS, 1),
        ("rule folder", "sub/a/.ruff.toml", SETTINGS, 1),
        ("middle pyproject", "sub/pyproject.toml", PYPROJECT, 1),
        ("pyproject without ruff", "sub/pyproject.toml", "[project]\nname = \"x\"\n", 0),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            f.write("ruff.toml", SETTINGS);
            f.write("sub/a/tao.toml", "version = 1\n");
            let (code, _, err) = f.call(ImportMode::Import, Some("sub/a/tao.toml"));
            assert_eq!(code, 0, "{case}: import: {err}");
            f.write(between, contents);
            let before = f.snapshot();
            let (code, _, err) = f.call(ImportMode::Restore, Some("sub/a/tao.toml"));
            assert_eq!(code, expected, "{case}: {err}");
            if expected == 1 {
                let shown = between.split('/').fold(f.project.clone(), |joined, part| joined.join(part));
                assert!(err.contains(&shown.display().to_string()), "{case}: {err}");
                assert_eq!(f.snapshot(), before, "{case}");
                assert!(f.project.join("ruff.toml.old").is_file(), "{case}");
            } else {
                assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes(), "{case}");
                assert_eq!(fs::read(f.project.join(between)).unwrap(), contents.as_bytes(), "{case}");
                assert!(!f.project.join("ruff.toml.old").exists(), "{case}");
            }
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn import_finds_parent_settings_and_preserves_other_config() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let original = "version = 1\n[[rule]]\nid = \"other\"\nengine = \"ruff\"\ncheck = \"B\"\nfix = \"Fix it.\"\nconfig = \"other.toml\"\n";
    f.write("sub/tao.toml", original);
    let (code, _, err) = f.call(ImportMode::Import, Some("sub/tao.toml"));
    assert_eq!(code, 0, "{err}");
    let rules = fs::read_to_string(f.project.join("sub/tao.toml")).unwrap();
    assert!(rules.contains(original.trim()), "{rules}");
    assert!(rules.contains("ruff-f") && rules.contains("ruff-e"), "{rules}");
    assert!(f.project.join("sub/tao-ruff.toml").exists());
    assert_eq!(fs::read_to_string(f.project.join("ruff.toml.old")).unwrap(), SETTINGS);
    assert!(!f.project.join("ruff.toml").exists());
}

#[test]
fn import_refusals_leave_files_unchanged() {
    for case in ["above top", "old taken", "invalid rules", "config names settings"] {
        let f = Fixture::new();
        match case {
            "above top" => fs::write(f.root.0.join("ruff.toml"), SETTINGS).unwrap(),
            "old taken" => { f.write("ruff.toml", SETTINGS); f.write("ruff.toml.old", "occupied\n"); }
            "invalid rules" => { f.write("ruff.toml", SETTINGS); f.write("tao.toml", "not = [toml\n"); }
            _ => { f.write("ruff.toml", SETTINGS); f.write("tao.toml", "version = 1\n[[rule]]\nid = \"existing\"\nengine = \"ruff\"\ncheck = \"B\"\nfix = \"Fix it.\"\nconfig = \"ruff.toml\"\n"); }
        }
        let before = f.snapshot();
        let (code, _, err) = f.call(ImportMode::Import, None);
        assert_eq!(code, 2, "{case}: {err}");
        assert_eq!(f.snapshot(), before, "{case}");
        assert!(!f.record().exists(), "{case}");
    }
}

#[cfg(unix)]
#[test]
fn import_unreadable_settings_rows() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let mut failures = Vec::new();
    for (case, name, unreadable) in [
        ("higher directory", ".ruff.toml", false),
        ("dangling link", "ruff.toml", false),
        ("later directory", "ruff.toml", false),
        ("higher unreadable file", ".ruff.toml", true),
        ("later unreadable file", "ruff.toml", true),
    ] {
        for mode in [ImportMode::Import, ImportMode::DryRun] {
            let result = std::panic::catch_unwind(|| {
                let f = Fixture::new();
                let path = f.project.join(name);
                match case {
                    "higher directory" => { fs::create_dir(&path).unwrap(); f.write("ruff.toml", SETTINGS); }
                    "dangling link" => { symlink("missing-target", &path).unwrap(); f.write("pyproject.toml", PYPROJECT); }
                    "later directory" => { f.write(".ruff.toml", SETTINGS); fs::create_dir(&path).unwrap(); }
                    "higher unreadable file" => { f.write(name, SETTINGS); f.write("ruff.toml", SETTINGS); }
                    _ => { f.write(".ruff.toml", SETTINGS); f.write(name, SETTINGS); }
                }
                let before = f.snapshot();
                if unreadable {
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
                }
                let (code, out, err) = f.call(mode, None);
                if unreadable {
                    assert_eq!(code, 2, "{case} {mode:?}: {err}");
                    let permissions = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
                    assert_eq!(permissions, 0o000, "{case} {mode:?}");
                    assert!(err.contains(path.to_str().unwrap()), "{case} {mode:?}: {err}");
                    assert!(out.is_empty(), "{case} {mode:?}: {out}");
                    assert_eq!(f.snapshot(), before, "{case} {mode:?}");
                    assert!(!f.record().exists(), "{case} {mode:?}");
                    return;
                }
                assert_eq!(code, 0, "{case} {mode:?}: {out} {err}");
                if case == "dangling link" {
                    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink(), "{case} {mode:?}");
                } else {
                    assert!(path.is_dir(), "{case} {mode:?}");
                }
                if mode == ImportMode::DryRun {
                    assert_eq!(f.snapshot(), before, "{case} {mode:?}");
                    assert!(!f.record().exists(), "{case} {mode:?}");
                    if case == "dangling link" {
                        assert!(out.contains(&format!("would cut from {}", f.project.join("pyproject.toml").display())), "{out}");
                    }
                } else if case == "higher directory" {
                    assert_eq!(fs::read(f.project.join("ruff.toml.old")).unwrap(), SETTINGS.as_bytes());
                    assert!(!f.project.join("ruff.toml").exists());
                } else if case == "dangling link" {
                    assert_eq!(fs::read(f.project.join("pyproject.toml.ruff.old")).unwrap(), CUT.as_bytes());
                }
            });
            if result.is_err() { failures.push(format!("{case} {mode:?}")); }
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

fn refusal_for_settings_verdict(mode: ImportMode, verdict: SettingsVerdict, why: &str) {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let before = f.snapshot();
    let toplevel = |_: &Path| Ok(f.project.clone());
    let settings_verdict = |_: &Path| verdict.clone();
    let world = ImportWorld { files: &host::Disk, toplevel: &toplevel, home: Some(f.home.clone()), now: &|| 1_700_000_000, settings_verdict: &settings_verdict };
    let args = ImportArgs { rules: None, mode };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_import(&args, &f.project, &world, &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(code, 2, "{err}");
    assert!(err.contains(f.project.join("ruff.toml").to_str().unwrap()), "{err}");
    assert!(err.contains(why), "{err}");
    assert!(err.starts_with("cctao:"), "{err}");
    assert!(out.is_empty(), "{}", String::from_utf8_lossy(&out));
    assert_eq!(f.snapshot(), before);
    assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes());
    assert_eq!(fs::read(f.project.join("tao.toml")).unwrap(), b"version = 1\n# keep this comment\n");
    assert!(!f.project.join("ruff.toml.old").exists());
    assert!(!f.project.join("tao-ruff.toml").exists());
    assert!(!f.record().exists());
}

macro_rules! settings_refusal_case {
    ($name:ident, $mode:expr, $verdict:expr, $why:expr) => {
        #[test]
        fn $name() { refusal_for_settings_verdict($mode, $verdict($why.to_string()), $why); }
    };
}

settings_refusal_case!(rejected_settings_import_refuses_without_changes, ImportMode::Import, SettingsVerdict::Rejected, "ruff rejected settings");
settings_refusal_case!(rejected_settings_dry_run_refuses_without_changes, ImportMode::DryRun, SettingsVerdict::Rejected, "ruff rejected settings");
settings_refusal_case!(not_run_settings_import_refuses_without_changes, ImportMode::Import, SettingsVerdict::NotRun, "ruff could not run");
settings_refusal_case!(not_run_settings_dry_run_refuses_without_changes, ImportMode::DryRun, SettingsVerdict::NotRun, "ruff could not run");

#[test]
fn dry_run_describes_move_without_changes() {
    for (name, contents, token) in [("ruff.toml", SETTINGS, "ruff.toml.old"), ("pyproject.toml", PYPROJECT, "pyproject.toml.ruff.old")] {
        let f = Fixture::new();
        f.write(name, contents);
        let before = f.snapshot();
        let (code, out, err) = f.call(ImportMode::DryRun, None);
        assert_eq!(code, 0, "{name}: {err}");
        assert!(out.contains(name) && out.contains(token), "{name}: {out}");
        assert_eq!(f.snapshot(), before, "{name}");
        assert!(!f.record().exists(), "{name}");
    }
}

#[test]
fn restore_changed_pyproject_preserves_edit() {
    let f = Fixture::new();
    f.write("pyproject.toml", PYPROJECT);
    assert_eq!(f.call(ImportMode::Import, None).0, 0);
    f.write("pyproject.toml", &format!("{REMAINDER}\n[tool.added]\nvalue = 42\n"));
    let (code, out, err) = f.call(ImportMode::Restore, None);
    assert_eq!(code, 0, "{err}");
    assert!(out.lines().any(|line| line == "put [tool.ruff] back after [project]"), "{out}");
    let text = fs::read_to_string(f.project.join("pyproject.toml")).unwrap();
    let parsed: toml::Value = toml::from_str(&text).unwrap();
    assert_eq!(parsed["tool"]["ruff"]["line-length"].as_integer(), Some(99));
    assert_eq!(parsed["tool"]["ruff"]["lint"]["select"].as_array().unwrap().len(), 2);
    assert_eq!(parsed["tool"]["added"]["value"].as_integer(), Some(42));
    assert!(text.find("[project]") < text.find("[tool.ruff]"));
    assert!(text.find("[tool.ruff]") < text.find("[tool.other]"));
}

#[test]
fn restore_keeps_changed_tao_ruff() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    assert_eq!(f.call(ImportMode::Import, None).0, 0);
    let edited = "line-length = 120\n";
    f.write("tao-ruff.toml", edited);
    let (code, out, err) = f.call(ImportMode::Restore, None);
    assert_eq!(code, 0, "{err}");
    assert_eq!(fs::read(f.project.join("tao-ruff.toml")).unwrap(), edited.as_bytes());
    assert!(out.contains(f.project.join("tao-ruff.toml").to_str().unwrap()), "{out}");
    assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes());
}

#[test]
fn restore_without_rule_file() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    assert_eq!(f.call(ImportMode::Import, None).0, 0);
    fs::remove_file(f.project.join("tao.toml")).unwrap();
    let (code, _, err) = f.call(ImportMode::Restore, None);
    assert_eq!(code, 0, "{err}");
    assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes());
}

#[test]
fn dry_run_without_home() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let before = f.snapshot();
    let toplevel = |_: &Path| Ok(f.project.clone());
    let world = ImportWorld { files: &host::Disk, toplevel: &toplevel, home: None, now: &|| 1_700_000_000, settings_verdict: &|_| SettingsVerdict::Accepted };
    let args = ImportArgs { rules: None, mode: ImportMode::DryRun };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_import(&args, &f.project, &world, &mut out, &mut err);
    let out = String::from_utf8(out).unwrap();
    let err = String::from_utf8(err).unwrap();
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("would rename"), "{out}");
    assert_eq!(f.snapshot(), before);
    assert!(!f.record().exists());
}

#[test]
fn import_existing_rule_receives_settings_config() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    f.write("tao.toml", "version = 1\n[[rule]]\nid = \"own-rule\"\nengine = \"ruff\"\ncheck = \"F\"\nseverity = \"error\"\nfix = \"Own fix.\"\n");
    let (code, _, err) = f.call(ImportMode::Import, None);
    assert_eq!(code, 0, "{err}");
    assert!(f.project.join("tao-ruff.toml").is_file());
    let file = parse_rule_file_at(&host::Disk, &f.project.join("tao.toml")).unwrap();
    let rule = file.rules.iter().find(|rule| rule.id == "own-rule").unwrap();
    assert_eq!(rule.check, "F");
    assert_eq!(rule.severity, Severity::Error);
    assert_eq!(rule.fix, "Own fix.");
    assert_eq!(rule.config.as_deref(), Some("tao-ruff.toml"));
}

#[cfg(unix)]
#[test]
fn import_refuses_symlinked_rule_file() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let path = f.project.join("tao.toml");
    let target = f.root.0.join("real-tao.toml");
    fs::rename(&path, &target).unwrap();
    symlink(&target, &path).unwrap();
    let before = f.snapshot();
    let (code, _, err) = f.call(ImportMode::Import, None);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains(path.to_str().unwrap()), "{err}");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(&target).unwrap(), b"version = 1\n# keep this comment\n");
    assert_eq!(f.snapshot(), before);
    assert!(!f.record().exists());
}

#[cfg(unix)]
#[test]
fn import_refuses_symlinked_pyproject() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let path = f.project.join("pyproject.toml");
    let target = f.root.0.join("real-pyproject.toml");
    fs::write(&target, PYPROJECT).unwrap();
    symlink(&target, &path).unwrap();
    let before = f.snapshot();
    let (code, _, err) = f.call(ImportMode::Import, None);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains(path.to_str().unwrap()), "{err}");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(&target).unwrap(), PYPROJECT.as_bytes());
    assert_eq!(f.snapshot(), before);
    assert!(!f.record().exists());
}

#[cfg(unix)]
#[test]
fn restore_refuses_symlinked_pyproject() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.write("pyproject.toml", PYPROJECT);
    assert_eq!(f.call(ImportMode::Import, None).0, 0);
    let path = f.project.join("pyproject.toml");
    let target = f.root.0.join("real-pyproject.toml");
    fs::rename(&path, &target).unwrap();
    symlink(&target, &path).unwrap();
    let before = f.snapshot();
    let (code, _, err) = f.call(ImportMode::Restore, None);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains(path.to_str().unwrap()), "{err}");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(&target).unwrap(), REMAINDER.as_bytes());
    assert_eq!(f.snapshot(), before);
}

#[test]
fn restore_refusals_leave_files_unchanged() {
    for case in ["missing old", "new ruff", "new .ruff.toml", "cut, new ruff.toml"] {
        let f = Fixture::new();
        if case == "cut, new ruff.toml" { f.write("pyproject.toml", PYPROJECT); }
        else { f.write("ruff.toml", SETTINGS); }
        assert_eq!(f.call(ImportMode::Import, None).0, 0);
        match case {
            "missing old" => fs::remove_file(f.project.join("ruff.toml.old")).unwrap(),
            "new .ruff.toml" => f.write(".ruff.toml", "line-length = 80\n"),
            "cut, new ruff.toml" => f.write("ruff.toml", "line-length = 80\n"),
            _ => f.write("ruff.toml", "new content\n"),
        }
        let before = f.snapshot();
        let (code, out, err) = f.call(ImportMode::Restore, None);
        assert_eq!(code, 1, "{case}: {out} {err}");
        let named = match case {
            "missing old" => "ruff.toml.old",
            "new .ruff.toml" => ".ruff.toml",
            _ => "ruff.toml",
        };
        assert!(format!("{out}{err}").contains(named), "{case}: {out} {err}");
        assert_eq!(f.snapshot(), before, "{case}");
    }
}

#[test]
fn restore_goes_ahead_past_a_folder_at_a_higher_settings_name() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    assert_eq!(f.call(ImportMode::Import, None).0, 0);
    fs::create_dir(f.project.join(".ruff.toml")).unwrap();
    let (code, _, err) = f.call(ImportMode::Restore, None);
    assert_eq!(code, 0, "{err}");
    assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes());
    assert!(!f.project.join("ruff.toml.old").exists());
}
