// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::write_compile_database::write_compile_database;
use ports::Files;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn database_write_refuses_a_link() {
    let top = Path::new(FAKE_TOP);
    let copy = top.join("copy");
    let source = top.join("compile_flags.txt");
    let place = copy.join("compile_flags.txt");
    let files = FakeFiles::new().with_file(&source, "-DHEAD\n").with_file(copy.join("keep"), "original")
        .with_link(&place, "keep");
    assert_eq!(write_compile_database(&source, &place, top, &copy, &files), Err("already exists".into()));
    assert_eq!(files.read_text(&place).unwrap(), "original");
}
