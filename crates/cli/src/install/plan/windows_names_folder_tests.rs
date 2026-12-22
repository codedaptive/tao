// codechi:test zut
//! Unit tests for windows_names_folder.rs: a PATH entry against the bin folder, as Windows compares folder names.

use std::ffi::OsStr;

use super::windows_names_folder;

#[test]
fn an_entry_names_the_folder_as_windows_compares_names() {
    let folder = r"C:\Users\Ann\.local\bin";
    let cases = [
        ("identical", r"C:\Users\Ann\.local\bin", folder, true),
        ("case differs", r"c:\users\ann\.local\BIN", folder, true),
        ("trailing backslash", r"C:\Users\Ann\.local\bin\", folder, true),
        ("trailing slash", r"C:\Users\Ann\.local\bin/", folder, true),
        ("trailing backslash on the folder", r"C:\Users\Ann\.local\bin", r"C:\Users\Ann\.local\bin\", true),
        ("a different folder", r"C:\Users\Ann\.cargo\bin", folder, false),
        ("a longer name", r"C:\Users\Ann\.local\bin2", folder, false),
        ("non-ASCII letters differ only in case", r"C:\Users\Émile\bin", r"C:\Users\émile\bin", false),
    ];
    for (case, entry, folder, names) in cases {
        assert_eq!(windows_names_folder(OsStr::new(entry), OsStr::new(folder)), names, "{case}");
    }
}
