use super::ruff_settings_file_in;
use std::path::{Path, PathBuf};

#[test]
fn ruff_settings_file_in_finds_nearest_by_precedence() {
    let rows: &[(&str, &str, &[(&str, &str)], Option<&str>)] = &[
        ("ruff", "/r/a/b", &[("/r/a/b/ruff.toml", "")], Some("/r/a/b/ruff.toml")),
        ("dot first", "/r/a/b", &[("/r/a/b/.ruff.toml", ""), ("/r/a/b/ruff.toml", "")], Some("/r/a/b/.ruff.toml")),
        ("ruff before pyproject", "/r/a/b", &[("/r/a/b/ruff.toml", ""), ("/r/a/b/pyproject.toml", "[tool.ruff]")], Some("/r/a/b/ruff.toml")),
        ("lint table", "/r/a/b", &[("/r/a/b/pyproject.toml", "[tool.ruff.lint]")], Some("/r/a/b/pyproject.toml")),
        ("skip unrelated", "/r/a/b", &[("/r/a/b/pyproject.toml", "[tool.other]"), ("/r/ruff.toml", "")], Some("/r/ruff.toml")),
        ("nearer", "/r/a/b", &[("/r/a/b/ruff.toml", ""), ("/r/.ruff.toml", "")], Some("/r/a/b/ruff.toml")),
        ("above top", "/r/a/b", &[("/ruff.toml", "")], None),
        ("nothing", "/r/a/b", &[], None),
        ("outside", "/x", &[("/x/ruff.toml", "")], Some("/x/ruff.toml")),
        ("outside ancestor ignored", "/x", &[("/ruff.toml", "")], None),
    ];
    for (name, folder, files, expected) in rows {
        let read = |path: &Path| files.iter().find(|(p, _)| Path::new(p) == path).map(|(_, text)| text.to_string());
        assert_eq!(ruff_settings_file_in(Path::new(folder), Path::new("/r"), &read), expected.map(PathBuf::from), "{name}");
    }
}
