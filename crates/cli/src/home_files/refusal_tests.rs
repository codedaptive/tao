// codechi:test zut
//! Unit tests for refusal: the message names the path, and the kind is Other.

use super::refusal;
use std::io;
use std::path::Path;

#[test]
fn refusal_names_the_path_it_will_not_write_through() {
    let error = refusal(Path::new("/home/someone/.config/cctao"));
    assert_eq!(error.to_string(), "/home/someone/.config/cctao is not where cctao writes under HOME");
    assert_eq!(error.kind(), io::ErrorKind::Other);
}
