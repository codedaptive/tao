// codechi:test zut
use super::{project_settings_of, ProjectSettings, Silencer, SilencerSource};
use ports::FileError;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};

#[test]
fn project_settings_of_detects_parent_dir_cycle() {
    let rows = [
        ("relative, through .", "sub/ruff.toml", "./ruff.toml", Path::new("sub").join("ruff.toml")),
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
    let malformed = format!("cannot read the ruff settings {}: TOML parse error at line 1", p.join("ruff.toml").display());
    let silencer = |file: &str, setting: &str, glob: Option<&str>, code: &str| Silencer {
        source: SilencerSource::Project, file: Some(p.join(file)), setting: setting.into(),
        glob: glob.map(String::from), selectors: vec![code.into()],
    };
    let rows: &[(&str, &str, &[(&str, &str)], Result<ProjectSettings, &str>)] = &[
        ("one ignore per selector", "/p/ruff.toml",
            &[("/p/ruff.toml", "[lint]\nselect = ['E']\nignore = ['E741', 'E501']")],
        Ok(ProjectSettings {
            path: p.join("ruff.toml"), chain: vec![p.join("ruff.toml")], selectors: vec!["E".into()],
            silencers: vec![
                silencer("ruff.toml", "lint.ignore", None, "E741"),
                silencer("ruff.toml", "lint.ignore", None, "E501"),
            ],
        })),
        ("only tool.ruff selectors", "/p/pyproject.toml", &[("/p/pyproject.toml",
            "[project]\nselect = ['B']\n[tool.ruff.lint]\nselect = ['E', 'F']\n[tool.black]\nselect = ['C']")],
        Ok(ProjectSettings {
            path: p.join("pyproject.toml"), chain: vec![p.join("pyproject.toml")],
            selectors: vec!["E".into(), "F".into()], silencers: vec![],
        })),
        ("extended silencers", "/p/ruff.toml", &[
            ("/p/ruff.toml", "extend = 'base.toml'\nextend-ignore = ['E711']\nextend-per-file-ignores = { 'a.py' = ['F401'] }\n[lint]\nextend-ignore = ['B']\nextend-per-file-ignores = { 'b.py' = ['F811'] }"),
            ("/p/base.toml", "extend-ignore = ['E741']"),
        ], Ok(ProjectSettings {
            path: p.join("ruff.toml"), chain: vec![p.join("ruff.toml"), p.join("base.toml")], selectors: vec![],
            silencers: vec![
                silencer("ruff.toml", "extend-ignore", None, "E711"),
                silencer("ruff.toml", "extend-per-file-ignores", Some("a.py"), "F401"),
                silencer("ruff.toml", "lint.extend-ignore", None, "B"),
                silencer("ruff.toml", "lint.extend-per-file-ignores", Some("b.py"), "F811"),
                silencer("base.toml", "extend-ignore", None, "E741"),
            ],
        })),
        ("wrong shapes", "/p/ruff.toml", &[("/p/ruff.toml",
            "select = 'E'\nextend-select = [1, false]\nignore = 'F'\nextend-ignore = [4]\nper-file-ignores = ['B']\nextend-per-file-ignores = { 'a.py' = 'E711' }")],
        Ok(ProjectSettings {
            path: p.join("ruff.toml"), chain: vec![p.join("ruff.toml")], selectors: vec![], silencers: vec![],
        })),
        ("malformed TOML", "/p/ruff.toml", &[("/p/ruff.toml", "[lint")], Err(&malformed)),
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
    let mut failed = Vec::new();
    for &(name, path, files, ref expected) in rows {
        let read = |path: &Path| {
            files.iter().find(|(p, _)| Path::new(p) == path)
                .map(|(_, text)| text.to_string())
                .ok_or(FileError::NotFound)
        };
        let got = project_settings_of(Path::new(path), &read);
        let matches = match (&got, expected) {
            (Err(error), Err(prefix)) if name == "malformed TOML" => error.starts_with(*prefix) && error.contains("[lint"),
            _ => got.as_ref().map_err(String::as_str) == expected.as_ref().map_err(|error| *error),
        };
        if !matches { failed.push((name, got)); }
    }
    assert!(failed.is_empty(), "wrong settings: {failed:?}");
}
