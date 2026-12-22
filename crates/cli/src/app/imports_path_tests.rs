// codechi:test zut
//! Tests for imports_path.rs: the record's path under a home folder.

use super::imports_path::imports_path;
use std::path::{Path, PathBuf};

#[test]
fn imports_path_is_under_the_state_folder() {
    assert_eq!(imports_path(Path::new("/h")), PathBuf::from("/h/.local/state/cctao/imports.jsonl"));
}
