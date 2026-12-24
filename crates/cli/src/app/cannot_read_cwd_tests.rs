// codechi:test zut

use super::cannot_read_cwd::cannot_read_cwd;
use std::io;

#[test]
fn cannot_read_cwd_escapes_controls_in_the_error() {
    for (name, message, expected) in [
        (
            "controls",
            "gone\u{1b}[2J\u{9b}",
            "cctao: cannot read the current directory: gone\\u{1b}[2J\\u{9b}\nnext: run cctao from a folder that exists\n",
        ),
        (
            "plain text",
            "gone",
            "cctao: cannot read the current directory: gone\nnext: run cctao from a folder that exists\n",
        ),
    ] {
        let mut err = Vec::new();
        cannot_read_cwd(&io::Error::other(message), &mut err);
        let text = String::from_utf8(err).unwrap();
        assert_eq!(text, expected, "{name}");
        assert!(!text.contains('\u{1b}'), "{name}");
        assert!(!text.contains('\u{9b}'), "{name}");
    }
}
