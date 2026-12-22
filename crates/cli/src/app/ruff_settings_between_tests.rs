// codechi:test zut
use super::ruff_settings_between::ruff_settings_between;
use std::path::{Path, PathBuf};

fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let bytes: &[u8] = match path.to_str() {
        Some("/p/a/b/u/pyproject.toml") => return Err("Permission denied".to_string()),
        Some("/q/a/ruff.toml" | "/p/ruff.toml" | "/p/a/b/ruff.toml" | "/p/a/m/ruff.toml" | "/p/a/s/.ruff.toml" | "/p/a/s/t/ruff.toml") => {
            b"line-length = 88\n"
        }
        Some("/p/a/r/pyproject.toml" | "/p/a/s/t/pyproject.toml") => b"[tool.ruff]\nline-length = 100\n",
        Some("/p/a/n/pyproject.toml") => b"[project]\nname = \"a\"\n",
        _ => return Ok(None),
    };
    Ok(Some(bytes.to_vec()))
}

#[test]
fn ruff_settings_between_rows() {
    let rows: [(&str, &str, &str, &[&str]); 9] = [
        ("rules folder is the settings folder", "/p/a/b", "/p/a/b", &[]),
        ("rules folder elsewhere", "/q/a/b", "/p", &[]),
        ("ruff.toml in the rule file's own folder", "/p/a/b", "/p/a", &["/p/a/b/ruff.toml"]),
        ("ruff.toml in a middle folder", "/p/a/m/x/y", "/p/a", &["/p/a/m/ruff.toml"]),
        ("pyproject.toml with tool.ruff", "/p/a/r", "/p/a", &["/p/a/r/pyproject.toml"]),
        ("pyproject.toml without tool.ruff", "/p/a/n", "/p/a", &[]),
        ("pyproject.toml that cannot be read", "/p/a/b/u", "/p/a/b", &["/p/a/b/u/pyproject.toml"]),
        ("a file in the settings folder is not named", "/p/x", "/p", &[]),
        (
            "several, nearest folder first, names in order",
            "/p/a/s/t",
            "/p",
            &["/p/a/s/t/ruff.toml", "/p/a/s/t/pyproject.toml", "/p/a/s/.ruff.toml"],
        ),
    ];
    for (name, rules_folder, settings_folder, want) in rows {
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(ruff_settings_between(Path::new(rules_folder), Path::new(settings_folder), &read), want, "{name}");
    }
}
