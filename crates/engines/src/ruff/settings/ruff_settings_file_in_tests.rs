// codechi:test zut
use super::ruff_settings_file_in;
use ports::FileError;
use std::path::{Path, PathBuf};

#[test]
fn ruff_settings_file_in_finds_nearest_by_precedence() {
    type File<'a> = (&'a str, Result<&'a str, FileError>);
    let rows: &[(&str, &str, &[File], Option<&str>)] = &[
        ("ruff", "/r/a/b", &[("/r/a/b/ruff.toml", Ok(""))], Some("/r/a/b/ruff.toml")),
        ("dot first", "/r/a/b", &[("/r/a/b/.ruff.toml", Ok("")), ("/r/a/b/ruff.toml", Ok(""))],
            Some("/r/a/b/.ruff.toml")),
        ("ruff before pyproject", "/r/a/b",
            &[("/r/a/b/ruff.toml", Ok("")), ("/r/a/b/pyproject.toml", Ok("[tool.ruff]"))], Some("/r/a/b/ruff.toml")),
        ("lint table", "/r/a/b", &[("/r/a/b/pyproject.toml", Ok("[tool.ruff.lint]"))], Some("/r/a/b/pyproject.toml")),
        ("skip unrelated", "/r/a/b", &[("/r/a/b/pyproject.toml", Ok("[tool.other]")), ("/r/ruff.toml", Ok(""))],
            Some("/r/ruff.toml")),
        ("malformed pyproject", "/r/a", &[("/r/a/pyproject.toml", Ok("not = [valid")), ("/r/ruff.toml", Ok(""))], Some("/r/ruff.toml")),
        ("malformed standalone", "/r/a", &[("/r/a/ruff.toml", Ok("not = [valid"))], Some("/r/a/ruff.toml")),
        ("malformed dotfile", "/r/a", &[("/r/a/.ruff.toml", Ok("not = [valid"))], Some("/r/a/.ruff.toml")),
        ("nearer", "/r/a/b", &[("/r/a/b/ruff.toml", Ok("")), ("/r/.ruff.toml", Ok(""))], Some("/r/a/b/ruff.toml")),
        ("permission denied", "/r/a", &[("/r/a/ruff.toml", Err(FileError::Other("permission denied".into()))), ("/r/ruff.toml", Ok(""))],
            Some("/r/a/ruff.toml")),
        ("directory", "/r/a", &[("/r/a/.ruff.toml", Err(FileError::NotAFile)), ("/r/a/ruff.toml", Ok(""))],
            Some("/r/a/ruff.toml")),
        ("not a folder", "/r/a", &[("/r/a/.ruff.toml", Err(FileError::NotAFolder)), ("/r/a/ruff.toml", Ok(""))],
            Some("/r/a/ruff.toml")),
        ("unreadable pyproject", "/r/a", &[("/r/a/pyproject.toml", Err(FileError::NotText))], Some("/r/a/pyproject.toml")),
        ("above top", "/r/a/b", &[("/ruff.toml", Ok(""))], None),
        ("nothing", "/r/a/b", &[], None),
        ("outside", "/x", &[("/x/ruff.toml", Ok(""))], Some("/x/ruff.toml")),
        ("outside ancestor ignored", "/x", &[("/ruff.toml", Ok(""))], None),
    ];
    let mut failed = Vec::new();
    for (name, folder, files, expected) in rows {
        let row = std::panic::catch_unwind(|| {
            let read = |path: &Path| {
                files.iter().find(|(p, _)| Path::new(p) == path)
                    .map_or(Err(FileError::NotFound), |(_, result)| result.clone())
                    .map(str::to_owned)
            };
            let found = ruff_settings_file_in(Path::new(folder), Path::new("/r"), &read);
            assert_eq!(found, expected.map(PathBuf::from), "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
