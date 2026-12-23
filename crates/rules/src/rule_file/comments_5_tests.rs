// codechi:test zut
use super::comments_1_tests::assert_comment_rules;
use super::comments_5::COMMENTS_5;
use super::standard_6::STANDARD_6;

#[test]
fn comments_5_holds_only_the_ten_comment_rules_unchanged_from_standard_6() {
    assert_comment_rules(&COMMENTS_5, &STANDARD_6);
}
