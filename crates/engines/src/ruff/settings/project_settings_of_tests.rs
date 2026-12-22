// codechi:test zut
use super::{project_settings_of, ProjectSettings, Silencer, SilencerSource};
use std::path::{Path, PathBuf};

#[test]
fn project_settings_of_reads_chain() {
    let unreadable = format!("cannot read the ruff settings {}: file missing", Path::new("/p").join("missing.toml").display());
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
            Err("the ruff settings /p/ruff.toml extend themselves")),
        ("unreadable extend", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = 'missing.toml'")],
            Err(&unreadable)),
        ("bad extend", "/p/ruff.toml",
            &[("/p/ruff.toml", "extend = 3")],
            Err("the ruff settings /p/ruff.toml have an extend that is not a path")),
    ];
    for (name, path, files, expected) in rows {
        let read = |path: &Path| {
            files.iter().find(|(p, _)| Path::new(p) == path)
                .map(|(_, text)| text.to_string())
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "file missing"))
        };
        assert_eq!(project_settings_of(Path::new(path), &read), expected.clone().map_err(str::to_string), "{name}");
    }
}
