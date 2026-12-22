// codechi:test zut
//! Unit tests for no_file_under_paths_why.rs: the why text a rule reports when none of its files lies under the paths given.

use super::NO_FILE_UNDER_PATHS_WHY;

#[test]
fn the_why_says_no_file_of_the_rule_lies_under_the_paths() {
    assert_eq!(NO_FILE_UNDER_PATHS_WHY, "no file of the rule under the paths given");
}
