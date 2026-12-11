//! ZUT for app/find_ruff_settings.rs: the file the import's search finds, read as absolute paths and parsed, from
//! literal files behind the read probe (the search itself: ruff_settings_search_tests.rs).

use super::find_ruff_settings::find_ruff_settings;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use toml::Table;

/// What a row expects: the file found, whether it is a pyproject.toml, its text, ruff's table as TOML text, how
/// many folders up it sits and the settings files not read beside it; or the start of the error, which must be one
/// line.
enum Want {
    Found(&'static str, bool, &'static str, &'static str, usize, &'static [&'static str]),
    None,
    Err(&'static str),
}

#[test]
fn find_ruff_settings_reads_the_settings_file_the_search_finds() {
    let ruff = "line-length = 88\n";
    let py_ruff = "[project]\nname = \"p\"\n[tool.ruff]\nline-length = 100\n[tool.ruff.lint]\nselect = [\"E\"]\n";
    let rows: Vec<(&str, &str, Vec<(&str, &[u8])>, Want)> = vec![
        ("ruff.toml in the folder", "/r/a", vec![("/r/a/ruff.toml", ruff.as_bytes())], Want::Found("/r/a/ruff.toml", false, ruff, "line-length = 88", 0, &[])),
        (
            "pyproject.toml with tool.ruff gives its tool.ruff table",
            "/r",
            vec![("/r/pyproject.toml", py_ruff.as_bytes())],
            Want::Found("/r/pyproject.toml", true, py_ruff, "line-length = 100\n[lint]\nselect = [\"E\"]", 0, &[]),
        ),
        (
            "two folders up, with ruff.toml and pyproject.toml's tool.ruff beside .ruff.toml not read",
            "/r/a/b",
            vec![
                ("/r/.ruff.toml", ruff.as_bytes()),
                ("/r/ruff.toml", ruff.as_bytes()),
                ("/r/pyproject.toml", py_ruff.as_bytes()),
                ("/r/a/pyproject.toml", b"[project]\nname = \"a\"\n"),
            ],
            Want::Found("/r/.ruff.toml", false, ruff, "line-length = 88", 2, &["/r/ruff.toml", "/r/pyproject.toml"]),
        ),
        (
            "a pyproject.toml without tool.ruff beside ruff.toml is not a settings file",
            "/r/a",
            vec![("/r/a/ruff.toml", ruff.as_bytes()), ("/r/a/pyproject.toml", b"[project]\nname = \"a\"\n")],
            Want::Found("/r/a/ruff.toml", false, ruff, "line-length = 88", 0, &[]),
        ),
        ("a folder outside the top finds nothing", "/elsewhere", vec![("/elsewhere/ruff.toml", ruff.as_bytes())], Want::None),
        ("ruff.toml not UTF-8", "/r", vec![("/r/ruff.toml", b"line-length = \xff\n")], Want::Err("/r/ruff.toml does not read: not UTF-8")),
        ("ruff.toml not TOML", "/r", vec![("/r/ruff.toml", b"line-length = \n")], Want::Err("/r/ruff.toml does not read: TOML parse error")),
        (
            "pyproject.toml not TOML stops the search",
            "/r/a",
            vec![("/r/a/pyproject.toml", b"[tool.ruff\n"), ("/r/ruff.toml", ruff.as_bytes())],
            Want::Err("/r/a/pyproject.toml does not read: TOML parse error"),
        ),
    ];
    let unreadable_rows = vec![
        (
            "unreadable .ruff.toml before readable ruff.toml", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/.ruff.toml"],
            Want::Err("/r/.ruff.toml cannot be read: Permission denied"),
        ),
        (
            "unreadable deeper pyproject before top settings", "/r/a",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/a/pyproject.toml"],
            Want::Err("/r/a/pyproject.toml cannot be read: Permission denied"),
        ),
        (
            "unreadable later ruff.toml beside found .ruff.toml", "/r",
            vec![("/r/.ruff.toml", ruff.as_bytes())], vec!["/r/ruff.toml"],
            Want::Found("/r/.ruff.toml", false, ruff, "line-length = 88", 0, &["/r/ruff.toml"]),
        ),
        (
            "unreadable later pyproject.toml beside found ruff.toml", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/pyproject.toml"],
            Want::Found("/r/ruff.toml", false, ruff, "line-length = 88", 0, &["/r/pyproject.toml"]),
        ),
        (
            "unreadable settings above found folder", "/r/a",
            vec![("/r/a/ruff.toml", ruff.as_bytes())], vec!["/r/.ruff.toml"],
            Want::Found("/r/a/ruff.toml", false, ruff, "line-length = 88", 0, &[]),
        ),
        (
            "invalid pyproject beside found ruff.toml is not read", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes()), ("/r/pyproject.toml", b"[tool.ruff\n")], vec![],
            Want::Found("/r/ruff.toml", false, ruff, "line-length = 88", 0, &["/r/pyproject.toml"]),
        ),
        (
            "invalid ruff.toml beside found .ruff.toml is not read", "/r",
            vec![("/r/.ruff.toml", ruff.as_bytes()), ("/r/ruff.toml", b"line-length = \n")], vec![],
            Want::Found("/r/.ruff.toml", false, ruff, "line-length = 88", 0, &["/r/ruff.toml"]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, folder, files, unreadable, want) in rows.into_iter()
        .map(|(name, folder, files, want)| (name, folder, files, vec![], want))
        .chain(unreadable_rows)
    {
        let result = std::panic::catch_unwind(|| {
            let files: HashMap<PathBuf, Vec<u8>> = files.into_iter().map(|(p, b)| (PathBuf::from(p), b.to_vec())).collect();
            let read = |path: &Path| {
                if unreadable.iter().any(|name| path == Path::new(name)) {
                    Err("Permission denied".to_string())
                } else {
                    Ok(files.get(path).cloned())
                }
            };
            let got = find_ruff_settings(Path::new(folder), Path::new("/r"), &read);
            match (want, got) {
                (Want::Found(file, pyproject, text, settings, up, not_read), Ok(Some(found))) => {
                    assert_eq!(found.file, PathBuf::from(file), "{name}");
                    assert_eq!(found.pyproject, pyproject, "{name}");
                    assert_eq!(found.text, text, "{name}");
                    assert_eq!(found.settings, settings.parse::<Table>().expect("literal TOML"), "{name}");
                    assert_eq!(found.up, up, "{name}");
                    assert_eq!(found.not_read, not_read.iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
                }
                (Want::None, Ok(None)) => {}
                (Want::Err(start), Err(why)) => {
                    assert!(why.starts_with(start), "{name}: {why}");
                    assert!(!why.contains('\n'), "{name}: {why}");
                }
                (_, got) => panic!("{name}: got {got:?}"),
            }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
