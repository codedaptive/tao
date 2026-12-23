// codechi:test zut
use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::Files;
use std::path::PathBuf;

#[test]
fn a_file_replacing_a_fifo_can_be_appended_and_renamed() {
    #[cfg(windows)]
    let dir = PathBuf::from(r"C:\fake-temp");
    #[cfg(not(windows))]
    let dir = PathBuf::from("/fake-temp");
    for case in ["remove_entry", "change_after", "rename", "with_file", "remove_temp_dir"] {
        let files = FakeFiles::new();
        let dir = if case == "remove_temp_dir" { files.make_temp_dir("fifo").unwrap() } else { dir.clone() };
        let path = dir.join("p");
        let to = dir.join("q");
        let mut files = files.with_fifo(&path);
        match case {
            "remove_entry" => {
                assert_eq!(files.remove_entry(&path), Ok(()));
                assert_eq!(files.write_new_file(&dir, "p", b"x", None), Ok(path.clone()));
            }
            "change_after" => {
                files = files.with_change_after(FilesOp::ResolveDir, 1, &path, Some(ScenarioEntry::File(b"x".to_vec())));
                assert_eq!(files.resolve_dir(&dir), Ok(dir.clone()));
            }
            "rename" => {
                files = files.with_file(&to, b"x");
                assert_eq!(files.rename(&to, &path), Ok(()));
            }
            "with_file" => files = files.with_file(&path, b"x"),
            "remove_temp_dir" => {
                assert_eq!(files.remove_temp_dir(&dir), Ok(()));
                assert_eq!(files.make_dir(&dir), Ok(()));
                assert_eq!(files.write_new_file(&dir, "p", b"x", None), Ok(path.clone()));
            }
            _ => unreachable!(),
        }
        assert_eq!(files.append(&path, b"y"), Ok(()), "{case}");
        assert_eq!(files.read_bytes(&path), Ok(b"xy".to_vec()), "{case}");
        assert_eq!(files.rename(&path, &to), Ok(()), "{case}");
        assert_eq!(files.read_bytes(&to), Ok(b"xy".to_vec()), "{case}");
    }
}
