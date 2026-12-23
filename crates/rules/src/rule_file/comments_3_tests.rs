// codechi:test zut
use super::comments_1_tests::assert_comment_rules;
use super::comments_3::COMMENTS_3;
use super::standard_4::STANDARD_4;

#[test]
fn comments_3_holds_only_the_ten_comment_rules_unchanged_from_standard_4() {
    assert_comment_rules(&COMMENTS_3, &STANDARD_4);
}
