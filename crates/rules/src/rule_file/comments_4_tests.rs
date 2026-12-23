// codechi:test zut
use super::comments_1_tests::assert_comment_rules;
use super::comments_4::COMMENTS_4;
use super::standard_5::STANDARD_5;

#[test]
fn comments_4_holds_only_the_ten_comment_rules_unchanged_from_standard_5() {
    assert_comment_rules(&COMMENTS_4, &STANDARD_5);
}
