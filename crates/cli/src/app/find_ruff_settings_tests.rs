// codechi:test zut

use super::find_ruff_settings::find_ruff_settings;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use toml::Table;

enum Want {
    Found(&'static str, bool, &'static str, &'static str, usize),
    None,
    Err(String, &'static str),
}

fn native(path: &str) -> String {
    path.split('/').skip(1).fold(PathBuf::from("/"), |joined, part| joined.join(part)).display().to_string()
}

const FIX: &str = "Fix that file, then import again.";
const MOVE: &str = "remove or merge it, then import again";

#[test]
fn find_ruff_settings_reads_the_settings_file_the_search_finds() {
    let ruff = "line-length = 88\n";
    let py_ruff = "[project]\nname = \"p\"\n[tool.ruff]\nline-length = 100\n[tool.ruff.lint]\nselect = [\"E\"]\n";
    let rows: Vec<(&str, &str, Vec<(&str, &[u8])>, Want)> = vec![
        ("empty tree", "/r/a", vec![], Want::None),
        ("non-table ruff", "/r", vec![("/r/pyproject.toml", b"tool.ruff = false")], Want::None),
        ("ruff.toml in the folder", "/r/a", vec![("/r/a/ruff.toml", ruff.as_bytes())], Want::Found("/r/a/ruff.toml", false, ruff, "line-length = 88", 0)),
        (
            "pyproject.toml with tool.ruff gives its tool.ruff table",
            "/r",
            vec![("/r/pyproject.toml", py_ruff.as_bytes())],
            Want::Found("/r/pyproject.toml", true, py_ruff, "line-length = 100\n[lint]\nselect = [\"E\"]", 0),
        ),
        ("two folders up", "/r/a/b", vec![("/r/.ruff.toml", ruff.as_bytes())], Want::Found("/r/.ruff.toml", false, ruff, "line-length = 88", 2)),
        (
            "two folders up, with ruff.toml and pyproject.toml's tool.ruff beside .ruff.toml",
            "/r/a/b",
            vec![
                ("/r/.ruff.toml", ruff.as_bytes()),
                ("/r/ruff.toml", ruff.as_bytes()),
                ("/r/pyproject.toml", py_ruff.as_bytes()),
                ("/r/a/pyproject.toml", b"[project]\nname = \"a\"\n"),
            ],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}, {}",
                native("/r/.ruff.toml"), native("/r/ruff.toml"), native("/r/pyproject.toml")), MOVE),
        ),
        (
            "a pyproject.toml without tool.ruff beside ruff.toml is not a settings file",
            "/r/a",
            vec![("/r/a/ruff.toml", ruff.as_bytes()), ("/r/a/pyproject.toml", b"[project]\nname = \"a\"\n")],
            Want::Found("/r/a/ruff.toml", false, ruff, "line-length = 88", 0),
        ),
        ("a folder outside the top finds nothing", "/elsewhere", vec![("/elsewhere/ruff.toml", ruff.as_bytes())], Want::None),
        ("ruff.toml not UTF-8", "/r", vec![("/r/ruff.toml", b"line-length = \xff\n")], Want::Err(format!("{} does not read: not UTF-8", native("/r/ruff.toml")), FIX)),
        ("ruff.toml not TOML", "/r", vec![("/r/ruff.toml", b"line-length = \n")], Want::Err(format!("{} does not read: TOML parse error at line 1, column 15", native("/r/ruff.toml")), FIX)),
        (
            "pyproject.toml not TOML stops the search",
            "/r/a",
            vec![("/r/a/pyproject.toml", b"[tool.ruff\n"), ("/r/ruff.toml", ruff.as_bytes())],
            Want::Err(format!("{} does not read: TOML parse error at line 1, column 11", native("/r/a/pyproject.toml")), FIX),
        ),
    ];
    let unreadable_rows = vec![
        (
            "unreadable .ruff.toml before readable ruff.toml", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/.ruff.toml"],
            Want::Err(format!("{} cannot be read: Permission denied", native("/r/.ruff.toml")), FIX),
        ),
        (
            "unreadable deeper pyproject before top settings", "/r/a",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/a/pyproject.toml"],
            Want::Err(format!("{} cannot be read: Permission denied", native("/r/a/pyproject.toml")), FIX),
        ),
        (
            "unreadable later ruff.toml beside found .ruff.toml", "/r",
            vec![("/r/.ruff.toml", ruff.as_bytes())], vec!["/r/ruff.toml"],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}",
                native("/r/.ruff.toml"), native("/r/ruff.toml")), MOVE),
        ),
        (
            "unreadable later pyproject.toml beside found ruff.toml", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes())], vec!["/r/pyproject.toml"],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}",
                native("/r/ruff.toml"), native("/r/pyproject.toml")), MOVE),
        ),
        (
            "unreadable settings above found folder", "/r/a",
            vec![("/r/a/ruff.toml", ruff.as_bytes())], vec!["/r/.ruff.toml"],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}",
                native("/r/a/ruff.toml"), native("/r/.ruff.toml")), MOVE),
        ),
        (
            "invalid pyproject beside found ruff.toml", "/r",
            vec![("/r/ruff.toml", ruff.as_bytes()), ("/r/pyproject.toml", b"[tool.ruff\n")], vec![],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}",
                native("/r/ruff.toml"), native("/r/pyproject.toml")), MOVE),
        ),
        (
            "invalid ruff.toml beside found .ruff.toml", "/r",
            vec![("/r/.ruff.toml", ruff.as_bytes()), ("/r/ruff.toml", b"line-length = \n")], vec![],
            Want::Err(format!("another ruff settings file the search would reach once {} is renamed or cut: {}",
                native("/r/.ruff.toml"), native("/r/ruff.toml")), MOVE),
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
                (Want::Found(file, pyproject, text, settings, up), Ok(Some(found))) => {
                    assert_eq!(found.file, PathBuf::from(file), "{name}");
                    assert_eq!(found.pyproject, pyproject, "{name}");
                    assert_eq!(found.text, text, "{name}");
                    assert_eq!(found.settings, settings.parse::<Table>().expect("literal TOML"), "{name}");
                    assert_eq!(found.up, up, "{name}");
                }
                (Want::None, Ok(None)) => {}
                (Want::Err(what, fix), Err(refused)) => {
                    assert_eq!(refused.what, what, "{name}");
                    assert_eq!(refused.fix, fix, "{name}");
                }
                (_, got) => panic!("{name}: got {got:?}"),
            }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
