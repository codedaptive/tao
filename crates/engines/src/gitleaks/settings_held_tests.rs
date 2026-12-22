// codechi:test rit
//! Unit tests for settings_held.rs, the cases that read no file: no paths, and a folder that does not exist.

use super::settings_held;
use rules::RelPath;
use std::path::Path;

#[test]
fn settings_held_cases() {
    let rows: [(&str, &[&str]); 2] = [("no paths", &[]), ("a folder that does not exist", &["sub", "inside.txt"])];
    for (case, only) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        assert!(!settings_held(Path::new("/engines-zut-no-such-folder"), &only), "{case}");
    }
}
