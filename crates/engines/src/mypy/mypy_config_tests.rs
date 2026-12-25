// codechi:test zut
use super::mypy_config;
use std::path::{Path, PathBuf};

const TOOL_MYPY: &str = "[tool.mypy]\nstrict = true\n";
const DENIED: &str = "denied";

type Row<'a> = (&'a str, &'a str, &'a str, Vec<(&'a str, &'a str)>, Result<Option<&'a str>, &'a str>);

#[test]
fn mypy_config_finds_the_file_mypy_reads() {
    let rows: Vec<Row> = vec![
        (
            "mypy.ini first",
            "/r",
            "/r",
            vec![("/r/mypy.ini", "x"), ("/r/.mypy.ini", ""), ("/r/pyproject.toml", TOOL_MYPY), ("/r/setup.cfg", "[mypy]\n")],
            Ok(Some("/r/mypy.ini")),
        ),
        ("an empty .mypy.ini before pyproject.toml", "/r", "/r", vec![("/r/.mypy.ini", ""), ("/r/pyproject.toml", TOOL_MYPY)], Ok(Some("/r/.mypy.ini"))),
        ("pyproject.toml before setup.cfg", "/r", "/r", vec![("/r/pyproject.toml", TOOL_MYPY), ("/r/setup.cfg", "[mypy]\n")], Ok(Some("/r/pyproject.toml"))),
        ("pyproject.toml without tool.mypy", "/r", "/r", vec![("/r/pyproject.toml", "[tool.ruff]\n"), ("/r/setup.cfg", "[mypy]\n")], Ok(Some("/r/setup.cfg"))),
        ("pyproject.toml that is not TOML", "/r", "/r", vec![("/r/pyproject.toml", "[tool.mypy\n")], Ok(None)),
        ("setup.cfg without [mypy]", "/r", "/r", vec![("/r/setup.cfg", "[flake8]\n[mypy-a]\n")], Ok(None)),
        ("walks up to a trimmed [mypy] line", "/r/a/b", "/r", vec![("/r/a/setup.cfg", "  [mypy]  \n"), ("/r/mypy.ini", "")], Ok(Some("/r/a/setup.cfg"))),
        ("the nearer directory wins", "/r/a", "/r", vec![("/r/a/pyproject.toml", TOOL_MYPY), ("/r/mypy.ini", "")], Ok(Some("/r/a/pyproject.toml"))),
        ("the top is searched", "/r/a", "/r", vec![("/r/mypy.ini", "")], Ok(Some("/r/mypy.ini"))),
        ("stops at the top", "/r/a/b", "/r/a", vec![("/r/mypy.ini", "")], Ok(None)),
        ("outside the top: the folder alone", "/x/a", "/r", vec![("/x/a/.mypy.ini", ""), ("/x/mypy.ini", "")], Ok(Some("/x/a/.mypy.ini"))),
        ("outside the top: no walk up", "/x/a", "/r", vec![("/x/mypy.ini", ""), ("/r/mypy.ini", "")], Ok(None)),
        ("a failed read before the file that counts", "/r/a", "/r", vec![("/r/a/setup.cfg", DENIED), ("/r/mypy.ini", "")], Err("no read")),
        ("a failed read after the file that counts", "/r/a", "/r", vec![("/r/a/mypy.ini", ""), ("/r/a/setup.cfg", DENIED)], Ok(Some("/r/a/mypy.ini"))),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(label, folder, top, files, want)| {
            let read = |path: &Path| match files.iter().find(|(at, _)| Path::new(at) == path) {
                Some(&(_, DENIED)) => Err("no read".to_string()),
                found => Ok(found.map(|(_, text)| text.to_string())),
            };
            let got = mypy_config(Path::new(folder), Path::new(top), &read);
            (got != want.map(|path| path.map(PathBuf::from)).map_err(String::from)).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
