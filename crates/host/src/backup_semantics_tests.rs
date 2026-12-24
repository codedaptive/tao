// codechi:test zut
use crate::BACKUP_SEMANTICS;

#[test]
fn backup_semantics_is_the_win32_flag() {
    assert_eq!(BACKUP_SEMANTICS, 0x0200_0000);
}
