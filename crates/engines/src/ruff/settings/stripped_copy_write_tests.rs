// codechi:test zut
use super::{project_settings_of, StrippedCopy};
use crate::fake_top::FAKE_TOP;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn stripped_copy_write() {
    let root = Path::new(FAKE_TOP);
    let folder = root.parent().unwrap().join("fake-temp/cctao-ruff-settings-0");
    let files = FakeFiles::new();
    let empty = super::ProjectSettings {
        path: root.join("ruff.toml"),
        chain: vec![],
        selectors: vec![],
        silencers: vec![],
    };
    assert!(StrippedCopy::write(&empty, &[], &files).is_err(), "empty chain");
    assert_eq!(files.read_info(&folder), Err(FileError::NotFound), "empty chain");
    let rows = [
        (
            "chain and silencers",
            "ruff.toml",
            "extend = 'base.toml'\nline-length = 100\nignore = ['E']\nextend-ignore = ['F']\nper-file-ignores = { 'a.py' = ['E'] }\nextend-per-file-ignores = { 'b.py' = ['F'] }\n[lint]\nselect = ['E']\nignore = ['E']\nextend-ignore = ['F']\nper-file-ignores = { 'a.py' = ['E'] }\nextend-per-file-ignores = { 'b.py' = ['F'] }",
            "line-length = 88\n[lint]\nignore = ['F401']\nselect = ['F']",
            "line-length = 100\n[lint]\nselect = ['E']",
            "line-length = 88\n[lint]\nselect = ['F']",
        ),
        (
            "pyproject",
            "pyproject.toml",
            "[project]\nname = 'example'\n[tool.ruff]\nextend = 'base.toml'\nline-length = 90\n[tool.ruff.lint]\nignore = ['E']\nselect = ['F']",
            "target-version = 'py311'",
            "line-length = 90\n[lint]\nselect = ['F']",
            "target-version = 'py311'",
        ),
    ];
    for (name, first_name, first, base, expected_first, expected_base) in rows {
        let first_path = root.join(first_name);
        let files = FakeFiles::new().with_file(&first_path, first).with_file(root.join("base.toml"), base);
        let settings = project_settings_of(&first_path, &|path| files.read_text(path)).unwrap();
        let texts = vec![(first_path.clone(), first.into()), (root.join("base.toml"), base.into())];
        let files = FakeFiles::new();
        let copy = StrippedCopy::write(&settings, &texts, &files).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(copy.path, folder.join("0-ruff.toml"), "{name}");
        assert_eq!(files.list(&folder).unwrap().len(), 2, "{name}");
        let mut first: toml::Table = toml::from_str(&files.read_text(&copy.path).unwrap()).unwrap();
        assert_eq!(first.remove("extend").and_then(|value| value.as_str().map(PathBuf::from)), Some(folder.join("1-ruff.toml")), "{name}");
        assert_eq!(first, toml::from_str::<toml::Table>(expected_first).unwrap(), "{name}");
        let base: toml::Table = toml::from_str(&files.read_text(&folder.join("1-ruff.toml")).unwrap()).unwrap();
        assert_eq!(base, toml::from_str::<toml::Table>(expected_base).unwrap(), "{name}");
    }
    for (name, op, call, error, expected) in [
        ("create fails", ports_fakes::FilesOp::MakeTempDir, 1, FileError::NotAFolder, "not a folder"),
        ("second write fails", ports_fakes::FilesOp::WriteNewFile, 2, FileError::Exists, "already exists"),
    ] {
        let path = root.join("ruff.toml");
        let files = FakeFiles::new().with_file(&path, "extend = 'base.toml'").with_file(root.join("base.toml"), "")
            .with_failing_call(op, call, error);
        let settings = project_settings_of(&path, &|path| files.read_text(path)).unwrap();
        let texts = vec![(path.clone(), "extend = 'base.toml'".into()), (root.join("base.toml"), "".into())];
        assert_eq!(StrippedCopy::write(&settings, &texts, &files).err().as_deref(), Some(expected), "{name}");
        assert_eq!(files.read_info(&folder), Err(FileError::NotFound), "{name}");
    }
    for (name, replacement, expected) in [
        ("missing extended file", None, "the ruff settings"),
        ("invalid extended file", Some("[lint"), "ruff settings"),
    ] {
        let first_path = root.join("ruff.toml");
        let base_path = root.join("base.toml");
        let original = FakeFiles::new().with_file(&first_path, "extend = 'base.toml'").with_file(&base_path, "");
        let settings = project_settings_of(&first_path, &|path| original.read_text(path)).unwrap();
        let files = FakeFiles::new();
        let mut texts = vec![(first_path, "extend = 'base.toml'".into())];
        if let Some(text) = replacement { texts.push((base_path.clone(), text.into())); }
        let error = StrippedCopy::write(&settings, &texts, &files).err().unwrap();
        if replacement.is_none() {
            assert_eq!(error, format!("the ruff settings {} were not read in this check", program_path::folded(&base_path).display()), "{name}");
        } else {
            assert!(error.starts_with(&format!("{expected} {}: ", program_path::folded(&base_path).display())), "{name}: {error}");
            assert!(error.contains("TOML parse error"), "{name}: {error}");
        }
        assert_eq!(files.read_info(&folder), Err(FileError::NotFound), "{name}");
    }
}
