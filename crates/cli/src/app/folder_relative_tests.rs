// codechi:test zut
//! Unit tests for folder_relative.rs: literal paths in, the relative path git reads (or None) out.

use super::folder_relative::folder_relative;
use std::path::Path;

/// (case, top, folder, file, expected)
type Row = (&'static str, &'static str, &'static str, &'static str, Option<&'static str>);

const ROWS: &[Row] = &[
    ("same folder", "/repo", "/repo", "/repo/x.yml", Some("x.yml")),
    ("file below folder", "/repo", "/repo", "/repo/rules/x.yml", Some("rules/x.yml")),
    ("folder is a subfolder", "/repo", "/repo/sub", "/repo/other/x.yml", Some("../other/x.yml")),
    ("folder is a subfolder, file in it", "/repo", "/repo/sub", "/repo/sub/x.yml", Some("x.yml")),
    ("file outside top", "/repo", "/repo", "/elsewhere/x.yml", None),
    ("file above top", "/repo", "/repo/sub", "/x.yml", None),
    ("sibling name prefix", "/repo", "/repo", "/repo2/x.yml", None),
    ("file is folder", "/repo", "/repo/sub", "/repo/sub", Some(".")),
];

#[cfg(windows)]
const EXTRA: &[Row] = &[
    ("verbatim drive", r"\\?\C:\repo", r"\\?\C:\repo", r"\\?\C:\repo\rules\x.yml", Some("rules/x.yml")),
    ("verbatim top, plain file", r"\\?\C:\repo", r"\\?\C:\repo", r"C:\repo\x.yml", None),
];
#[cfg(not(windows))]
const EXTRA: &[Row] = &[];

#[test]
fn folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top() {
    for (name, top, folder, file, expected) in ROWS.iter().chain(EXTRA) {
        let got = folder_relative(Path::new(top), Path::new(folder), Path::new(file));
        assert_eq!(got.as_deref(), *expected, "{name}");
    }
}
