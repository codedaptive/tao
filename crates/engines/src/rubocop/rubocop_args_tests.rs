// codechi:test zut
//! Unit tests for rubocop_args.rs: `--no-server` off Windows only. Both platforms' rows run everywhere.

use super::rubocop_args;

#[test]
fn rubocop_args_per_platform() {
    let unix = ["--cache", "false", "--no-server", "--format", "json", "--ignore-disable-comments"];
    let windows = ["--cache", "false", "--format", "json", "--ignore-disable-comments"];
    assert_eq!(rubocop_args(false), unix, "unix");
    assert_eq!(rubocop_args(true), windows, "windows");
}
