// codechi:test zut
use super::ruff_settings_there::ruff_settings_there;
use std::path::{Path, PathBuf};

fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    if path.starts_with("/u") {
        return Err("Permission denied".to_string());
    }
    let bytes: &[u8] = match path.to_str() {
        Some("/r/ruff.toml") | Some("/r/.ruff.toml") => b"line-length = 88\n",
        Some("/r/pyproject.toml") => b"[tool.ruff]\nline-length = 100\n",
        Some("/r/a/pyproject.toml") => b"[project]\nname = \"a\"\n",
        Some("/r/b/pyproject.toml") => b"[tool.ruff\n",
        _ => return Ok(None),
    };
    Ok(Some(bytes.to_vec()))
}

#[test]
fn ruff_settings_there_rows() {
    let rows: [(&str, &[&str], &[&str]); 6] = [
        ("ruff.toml there", &["/r/ruff.toml"], &["/r/ruff.toml"]),
        ("absent", &["/r/a/ruff.toml"], &[]),
        ("pyproject.toml with tool.ruff", &["/r/pyproject.toml"], &["/r/pyproject.toml"]),
        ("pyproject.toml without tool.ruff", &["/r/a/pyproject.toml"], &[]),
        ("pyproject.toml not TOML", &["/r/b/pyproject.toml"], &["/r/b/pyproject.toml"]),
        (
            "unreadable of any name, kept in order",
            &["/u/pyproject.toml", "/r/a/.ruff.toml", "/r/.ruff.toml", "/u/ruff.toml"],
            &["/u/pyproject.toml", "/r/.ruff.toml", "/u/ruff.toml"],
        ),
    ];
    for (name, files, want) in rows {
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(ruff_settings_there(&files, &read), want, "{name}");
    }
}
