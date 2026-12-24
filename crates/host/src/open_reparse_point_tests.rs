// codechi:test zut
use crate::OPEN_REPARSE_POINT;

#[test]
fn open_reparse_point_is_the_win32_flag() {
    assert_eq!(OPEN_REPARSE_POINT, 0x0020_0000);
}
