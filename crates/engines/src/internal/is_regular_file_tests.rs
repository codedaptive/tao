// codechi:test zut
use crate::is_regular_file::is_regular_file;
use std::path::Path;

#[test]
fn the_top_and_parent_steps_are_not_files_below_the_top() {
    for path in ["root", "root/../file"] {
        assert!(!is_regular_file(Path::new("root"), Path::new(path)), "{path}");
    }
}
