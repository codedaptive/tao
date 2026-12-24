// codechi:test zut

use super::pick_escaped::pick_escaped;
use crate::Harness;

#[test]
fn pick_escaped_escapes_controls_in_invalid_answer() {
    let mut err = Vec::new();
    let result = pick_escaped(&[Harness::Claude], &mut "x\u{1b}y\n".as_bytes(), &mut err).unwrap();
    assert!(result.is_empty());
    let text = String::from_utf8(err).unwrap();
    assert!(text.ends_with("'x\\u{1b}y' is not one of the choices; no harness wired\n"));
    assert!(!text.contains('\u{1b}'));
}
