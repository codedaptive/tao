// codechi:test zut
//! Unit tests for head_top_forms.rs: the canonical top first, then its verbatim-free and (on macOS) `/private`-free forms.

use crate::head_top_forms::head_top_forms;
use std::path::{Path, PathBuf};

#[test]
fn a_top_is_named_by_each_form_a_tool_may_write() {
    let private_var: &[&str] =
        if cfg!(target_os = "macos") { &["/private/var/w/top", "/var/w/top"] } else { &["/private/var/w/top"] };
    let cases: [(&str, &[&str]); 4] = [
        ("/h/top", &["/h/top"]),
        ("/private/var/w/top", private_var),
        ("/private", &["/private"]),
        (r"\\?\C:\work\top", &[r"\\?\C:\work\top", r"C:\work\top"]),
    ];
    for (top, want) in cases {
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(head_top_forms(Path::new(top)), want, "{top}");
    }
}
