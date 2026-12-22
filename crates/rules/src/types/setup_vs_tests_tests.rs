// codechi:test zut
//! Unit tests for setup_vs_tests.rs: the `count` param value that turns count mode on.

use super::SETUP_VS_TESTS;

#[test]
fn the_count_param_value_turns_on_setup_vs_tests_mode() {
    assert_eq!(SETUP_VS_TESTS, "setup-vs-tests");
}
