// codechi:test zut
use crate::too_many_lines::too_many_lines;
use crate::types::Stop;
use std::path::Path;

#[test]
fn names_the_path_without_an_exit_code() {
    assert_eq!(too_many_lines(Path::new("src/lib.rs")), Stop::Failed {
        code: None,
        stderr: "src/lib.rs has more lines than cctao counts".to_string(),
    });
}
