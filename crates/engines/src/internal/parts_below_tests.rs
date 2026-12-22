// codechi:test zut
//! Unit tests for parts_below.rs: a path below the folder splits into its plain names, the folder itself into none, and a
//! path with a `..` or another non-plain part is outside it.

use crate::parts_below::parts_below;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn the_plain_names_below_the_folder_or_outside() {
    let rows: [(&str, &str, Result<Vec<&OsStr>, String>); 4] = [
        ("a file two levels down", "/r/a/b.yml", Ok(vec![OsStr::new("a"), OsStr::new("b.yml")])),
        ("a file in another folder", "/other/b.yml", Err("ast-grep rule b.yml is outside the rule file's folder".to_string())),
        ("the folder itself", "/r", Ok(vec![])),
        ("a .. below the folder", "/r/a/../b.yml", Err("ast-grep rule b.yml is outside the rule file's folder".to_string())),
    ];
    for (name, path, want) in rows {
        assert_eq!(parts_below(Path::new("/r"), Path::new(path), "b.yml"), want, "{name}");
    }
}
