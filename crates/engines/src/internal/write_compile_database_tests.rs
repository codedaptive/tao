// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::write_compile_database::write_compile_database;
use ports::{FileKind, Files};
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn write_compile_database_cases() {
    let top = Path::new(FAKE_TOP);
    let copy = top.join("copy");
    let source = top.join("compile_flags.txt");
    let link = copy.join("compile_flags.txt");
    for (label, files, place, expected, text) in [
        (
            "link destination",
            FakeFiles::new()
                .with_file(&source, "-DHEAD\n")
                .with_file(copy.join("keep"), "original")
                .with_link(&link, "keep"),
            link,
            Err("already exists".into()),
            "original",
        ),
        (
            "missing parents",
            FakeFiles::new().with_file(&source, "-DHEAD\n").with_folder(&copy),
            copy.join("out").join("deep").join("compile_flags.txt"),
            Ok(()),
            "-DHEAD\n",
        ),
    ] {
        assert_eq!(write_compile_database(&source, &place, top, &copy, &files), expected, "{label}");
        if expected.is_ok() {
            assert_eq!(files.read_info(place.parent().unwrap()).map(|info| info.kind), Ok(FileKind::Folder), "{label}");
        }
        assert_eq!(files.read_text(&place).as_deref(), Ok(text), "{label}");
    }
}
