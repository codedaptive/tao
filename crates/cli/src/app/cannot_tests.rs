// codechi:test zut
use super::cannot::cannot;

#[test]
fn an_unrecordable_path_refusal_is_written_as_given_and_returns_1() {
    let mut err = Vec::new();
    let code = cannot(
        "install",
        "the path \"/h\\nfile /victim\" is not valid UTF-8 or holds a newline, carriage return or tab, which the \
         install record cannot hold",
        "Use a HOME, project folder and binary path that are valid UTF-8 with no newline, carriage return or tab; then \
         run cctao install again.",
        &mut err,
    );
    assert_eq!(code, 1);
    assert_eq!(
        err,
        b"cctao: cannot install: the path \"/h\\nfile /victim\" is not valid UTF-8 or holds a newline, carriage return \
          or tab, which the install record cannot hold\nnext: Use a HOME, project folder and binary path that are \
          valid UTF-8 with no newline, carriage return or tab; then run cctao install again.\n"
    );
}

#[test]
fn a_disk_error_is_written_after_the_prefix_and_returns_1() {
    let mut err = Vec::new();
    let code = cannot("install", "disk full", "Fix the cause above and run cctao install again.", &mut err);
    assert_eq!(code, 1);
    assert_eq!(err, b"cctao: cannot install: disk full\nnext: Fix the cause above and run cctao install again.\n");
}

#[test]
fn with_the_record_kept_it_writes_the_error_and_run_uninstall_again() {
    let mut err = Vec::new();
    let code = cannot("uninstall", "permission denied", "Fix the cause above and run cctao uninstall again.", &mut err);
    assert_eq!(code, 1);
    assert_eq!(
        err,
        b"cctao: cannot uninstall: permission denied\nnext: Fix the cause above and run cctao uninstall again.\n"
    );
}

#[test]
fn with_the_record_removed_it_writes_the_error_and_the_by_hand_step() {
    let mut err = Vec::new();
    let code = cannot(
        "uninstall",
        "folder busy",
        "The record is removed; remove each of these folders by hand only if it is empty: /h/.local/state/cctao.",
        &mut err,
    );
    assert_eq!(code, 1);
    assert_eq!(
        err,
        b"cctao: cannot uninstall: folder busy\nnext: The record is removed; remove each of these folders by hand only \
          if it is empty: /h/.local/state/cctao.\n"
    );
}
