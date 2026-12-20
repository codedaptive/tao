// codechi:test zit
use crate::entry::TempDir;
use crate::write_compile_database::write_compile_database;
use std::fs;

#[test]
fn flags_are_rebased_and_io_errors_leave_existing_files_intact() {
    let temp = TempDir::write("database", "compile_flags.txt", "-Iinc\n").unwrap();
    let top = temp.path.canonicalize().unwrap();
    let source = top.join("compile_flags.txt");
    let copy = top.join("copy");
    fs::create_dir(&copy).unwrap();
    let place = copy.join("compile_flags.txt");
    write_compile_database(&source, &place, &top, &copy).unwrap();
    let expected = format!("-I{}\n", crate::strip_verbatim_disk::strip_verbatim_disk(&copy).join("inc").display());
    assert_eq!(fs::read_to_string(&place).unwrap(), expected);
    fs::write(&source, "-Dchanged\n").unwrap();
    let missing = top.join("missing");
    let blocked = place.join("sub/compile_flags.txt");
    let absent = fs::metadata(&missing).unwrap_err().to_string();
    for (input, dest, base, error) in [
        (&missing, &place, &copy, absent.clone()),
        (&source, &place, &missing, absent),
        (&source, &blocked, &copy, fs::create_dir_all(place.join("sub")).unwrap_err().to_string()),
        (&source, &place, &copy, fs::File::create_new(&place).unwrap_err().to_string()),
    ] {
        assert_eq!(write_compile_database(input, dest, &top, base), Err(error), "{input:?} {dest:?} {base:?}");
    }
    assert_eq!(fs::read_to_string(place).unwrap(), expected);
    fs::remove_dir_all(copy).unwrap();
}
