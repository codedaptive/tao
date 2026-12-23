// codechi:test zut
use super::baseline_set_digest::baseline_set_digest;
use super::comments_1_tests::assert_comment_rules;
use super::comments_2::COMMENTS_2;
use super::standard_3::STANDARD_3;

#[test]
fn comments_2_holds_only_the_ten_comment_rules_unchanged_from_standard_3() {
    assert_comment_rules(&COMMENTS_2, &STANDARD_3);
}

#[test]
fn comments_2_is_frozen_as_released() {
    assert_eq!(
        baseline_set_digest(&COMMENTS_2),
        0xe530_1acf_57ca_888f,
        "comments@2 is released and frozen: its set.toml, YAML or case files differ from the released ones. Put the change in comments@3 instead."
    );
}
