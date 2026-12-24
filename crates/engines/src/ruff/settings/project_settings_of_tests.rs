// codechi:test zut
use super::{project_settings_of, ProjectSettings, Silencer, SilencerSource};
use ports::FileError;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};

#[test]
fn project_settings_of_detects_parent_dir_cycle() {
    let rows = [
        ("relative, through ..", "sub/ruff.toml", "../sub/ruff.toml", Path::new("sub").join("ruff.toml")),
        ("absolute, climbing past the root", "/p/ruff.toml", "../../p/ruff.toml",
            Path::new(MAIN_SEPARATOR_STR).join("p").join("ruff.toml")),
    ];
    for (case, start, extend, expected) in rows {
        let calls = Cell::new(0);
        let read = |_: &Path| {
            calls.set(calls.get() + 1);
            if calls.get() > 50 {
                return Err(FileError::NotFound);
            }
            Ok(format!("extend = {extend:?}"))
        };
        let error = project_settings_of(Path::new(start), &read).unwrap_err();
        assert_eq!(error, format!("the ruff settings {} extend themselves", expected.display()), "{case}");
        assert_eq!(calls.get(), 1, "{case}");
    }
}

#[test]
fn project_settings_of_reads_the_folded_extend() {
    let expected = [Path::new("r").join("link").join("ruff.toml"), Path::new("r").join("x").join("ruff.toml")];
    let start = Path::new(".").join(&expected[0]);
    let reads = RefCell::new(Vec::new());
    let result = project_settings_of(&start, &|path| {
        reads.borrow_mut().push(path.to_path_buf());
        if path == expected[0] {
            Ok("extend = \"../x/ruff.toml\"".into())
        } else if path == expected[1] {
            Ok(String::new())
        } else {
            Err(FileError::NotFound)
        }
    });
    assert_eq!(reads.into_inner(), expected);
    let settings = result.unwrap();
    assert_eq!(settings.path, expected[0]);
    assert_eq!(settings.chain, expected);
}

#[test]
fn project_settings_of_reads_chain() {
    let p = Path::new(MAIN_SEPARATOR_STR).join("p");
    let unreadable = format!("cannot read the ruff settings {}: no such file or folder", p.join("missing.toml").display());
    let cycle = format!("the ruff settings {} extend themselves", p.join("ruff.toml").display());
    let not_a_path = format!("the ruff settings {} have an extend that is not a path", p.join("ruff.toml").display());
    let rows: &[(&str, &str, &[(&str, &str)], Result<ProjectSettings, &str>)] = &[
        ("plain", "/p/ruff.toml",
            &[("/p/ruff.toml", "[lint]\nselect = ['E', 'F']\nignore = ['E741']")],
        Ok(ProjectSettings {
            path: PathBuf::from("/p/ruff.toml"),
            chain: vec![PathBuf::from("/p/ruff.toml")],
            selectors: vec!["E".into(), "F".into()],
            silencers: vec![Silencer { source: SilencerSource::Project,
                file: Some(PathBuf::from("/p/ruff.toml")),
                setting: "lint.ignore".into(),
                glob: None,
                selectors: vec!["E741".into()] }],
        })),
        ("extend", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = 'cfg/base.toml'\n[lint]\nextend-select = ['E7']"),
            ("/p/cfg/base.toml", "select = ['F']\n[lint.per-file-ignores]\n'pkg/*' = ['F401']")],
        Ok(ProjectSettings {
            path: PathBuf::from("/p/ruff.toml"),
            chain: vec![PathBuf::from("/p/ruff.toml"), PathBuf::from("/p/cfg/base.toml")],
            selectors: vec!["F".into(), "E7".into()],
            silencers: vec![Silencer { source: SilencerSource::Project,
                file: Some(PathBuf::from("/p/cfg/base.toml")),
                setting: "lint.per-file-ignores".into(),
                glob: Some("pkg/*".into()),
                selectors: vec!["F401".into()] }],
        })),
        ("pyproject", "/p/pyproject.toml", &[("/p/pyproject.toml", "[tool.ruff.lint]\nselect = ['E']")],
        Ok(ProjectSettings {
            path: PathBuf::from("/p/pyproject.toml"),
            chain: vec![PathBuf::from("/p/pyproject.toml")],
            selectors: vec!["E".into()], silencers: vec![],
        })),
        ("no selector", "/p/ruff.toml",
            &[("/p/ruff.toml", "")],
        Ok(ProjectSettings {
            path: PathBuf::from("/p/ruff.toml"),
            chain: vec![PathBuf::from("/p/ruff.toml")],
            selectors: vec![], silencers: vec![],
        })),
        ("replacement order", "/p/ruff.toml",
            &[("/p/ruff.toml", "select = ['E']\nextend-select = ['F']\n[lint]\nselect = ['B']\nextend-select = ['C']")],
        Ok(ProjectSettings {
            path: PathBuf::from("/p/ruff.toml"),
            chain: vec![PathBuf::from("/p/ruff.toml")],
            selectors: vec!["B".into(), "C".into()], silencers: vec![],
        })),
        ("cycle", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = '/p/base.toml'"), ("/p/base.toml", "extend = '/p/ruff.toml'")],
            Err(&cycle)),
        ("unreadable extend", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = 'missing.toml'")],
            Err(&unreadable)),
        ("bad extend", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = 3")],
            Err(&not_a_path)),
    ];
    for (name, path, files, expected) in rows {
        let read = |path: &Path| {
            files.iter().find(|(p, _)| Path::new(p) == path)
                .map(|(_, text)| text.to_string())
                .ok_or(FileError::NotFound)
        };
        assert_eq!(project_settings_of(Path::new(path), &read), expected.clone().map_err(str::to_string), "{name}");
    }
}
