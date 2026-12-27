// codechi:test zut

use super::ruff_files_there::ruff_files_there;
use ports::FileError;
use std::cell::RefCell;
use std::path::Path;

#[test]
fn ruff_files_there_rows() {
    let folder = Some(Path::new("project"));
    let dot = if cfg!(windows) { r"project\.ruff.toml" } else { "project/.ruff.toml" };
    let plain = if cfg!(windows) { r"project\ruff.toml" } else { "project/ruff.toml" };
    for (name, parent, hidden, visible, expected) in [
        ("no folder", None, Ok(true), Ok(true), vec![]),
        ("both regular", folder, Ok(true), Ok(true), vec![dot, plain]),
        ("only ruff.toml", folder, Ok(false), Ok(true), vec![plain]),
        ("lookup error", folder, Err(FileError::Other("permission denied".to_string())), Ok(true), vec![plain]),
        ("skip pyproject.toml", folder, Ok(false), Ok(false), vec![]),
    ] {
        let asked = RefCell::new(Vec::new());
        let got = ruff_files_there(parent, &|path| {
            asked.borrow_mut().push(path.to_path_buf());
            if path == Path::new(dot) { hidden.clone() } else { visible.clone() }
        });
        assert_eq!(got, expected, "{name}");
        assert!(!asked.borrow().iter().any(|path| path.ends_with("pyproject.toml")), "{name}");
        assert_eq!(asked.borrow().is_empty(), parent.is_none(), "{name}");
    }
}
