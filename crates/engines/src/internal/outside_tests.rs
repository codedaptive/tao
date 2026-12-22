// codechi:test zut
//! Unit tests for outside.rs: the refusal names the check and says it is outside the rule file's folder.

use crate::outside::outside;

#[test]
fn the_refusal_names_the_check() {
    assert_eq!(outside("../x.yml"), "ast-grep rule ../x.yml is outside the rule file's folder");
}
