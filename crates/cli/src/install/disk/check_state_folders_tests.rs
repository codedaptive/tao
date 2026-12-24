// codechi:test zut
use super::check_state_folders;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn check_state_folders_returns_the_first_look_error() {
    let look = |folder: &Path| {
        assert_eq!(folder, Path::new("home/.local"), "first folder denied");
        Err(ErrorKind::PermissionDenied.into())
    };
    let result = check_state_folders(Path::new("home"), Path::new("home/.local/state/cctao"), &look);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied, "first folder denied");
}
