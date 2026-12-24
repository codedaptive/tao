// codechi:test zut
use super::recheck_state_folders;
use crate::install::plan::FolderLook;
use std::io::ErrorKind;
use std::path::PathBuf;

#[test]
fn recheck_state_folders_returns_the_look_error() {
    let mut looked = [(PathBuf::from("home/.local"), FolderLook::Folder(Some((1, 2))))];
    let result = recheck_state_folders(&mut looked, &|_| Err(ErrorKind::PermissionDenied.into()));
    assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied, "known folder denied");
}
