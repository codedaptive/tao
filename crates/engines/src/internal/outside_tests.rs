// codechi:test zut
use crate::outside::outside;

#[test]
fn the_refusal_names_the_check() {
    assert_eq!(outside("../x.yml"), "ast-grep rule ../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)");
}
