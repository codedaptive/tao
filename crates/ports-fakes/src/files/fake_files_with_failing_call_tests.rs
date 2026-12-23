// codechi:test zut
use super::{FakeFiles, FilesOp};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn failing_call_counts_outermost_calls_and_leaves_no_effect() {
    #[cfg(windows)]
    let temp = PathBuf::from(r"C:\fake-temp");
    #[cfg(not(windows))]
    let temp = PathBuf::from("/fake-temp");
    for (name, op, n, error) in [
        ("engines File reach", FilesOp::MakeTempFile, 1, FileError::Changed),
        ("engines Dir reach make", FilesOp::MakeTempDir, 1, FileError::Outside),
        ("engines Dir reach write", FilesOp::WriteNewFile, 1, FileError::Link),
        ("second temp directory", FilesOp::MakeTempDir, 2, FileError::HardLinked),
        ("outermost only", FilesOp::ReadBytes, 1, FileError::NotText),
    ] {
        let source = temp.join("source");
        let files = FakeFiles::new().with_file(&source, b"hello")
            .with_failing_call(op, n, error.clone());
        match name {
            "engines File reach" => {
                let before = files.list(&temp).unwrap();
                assert_eq!(files.make_temp_file("probe", "txt", b"x"), Err(error), "{name}");
                assert_eq!(files.list(&temp).unwrap(), before, "{name}");
                assert!(files.make_temp_file("probe", "txt", b"x").is_ok(), "{name}");
            }
            "engines Dir reach make" => {
                let before = files.list(&temp).unwrap();
                assert_eq!(files.make_temp_dir("probe"), Err(error), "{name}");
                assert_eq!(files.list(&temp).unwrap(), before, "{name}");
                assert!(files.make_temp_dir("probe").is_ok(), "{name}");
            }
            "engines Dir reach write" => {
                let dir = files.make_temp_dir("probe").unwrap();
                assert_eq!(files.write_new_file(&dir, "x", b"x", None), Err(error), "{name}");
                assert_eq!(files.read_info(&dir.join("x")), Err(FileError::NotFound), "{name}");
                assert!(files.write_new_file(&dir, "x", b"x", None).is_ok(), "{name}");
            }
            "second temp directory" => {
                assert!(files.make_temp_dir("probe").is_ok(), "{name}");
                let before = files.list(&temp).unwrap();
                assert_eq!(files.make_temp_dir("probe"), Err(error), "{name}");
                assert_eq!(files.list(&temp).unwrap(), before, "{name}");
                assert!(files.make_temp_dir("probe").is_ok(), "{name}");
            }
            "outermost only" => {
                assert_eq!(files.read_text(&source), Ok("hello".into()), "{name}");
                assert_eq!(files.read_bytes(&source), Err(error), "{name}");
                assert_eq!(files.read_bytes(&source), Ok(b"hello".to_vec()), "{name}");
            }
            _ => unreachable!(),
        }
    }
}
