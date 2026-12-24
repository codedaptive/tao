// codechi:test zut
use super::{FakeFiles, FilesOp};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn short_write_on_write_new_file_make_temp_file_copy_file_not_append() {
    #[cfg(windows)]
    let temp = PathBuf::from(r"C:\fake-temp");
    #[cfg(not(windows))]
    let temp = PathBuf::from("/fake-temp");
    for (name, op) in [
        ("write_new_file", FilesOp::WriteNewFile),
        ("make_temp_file", FilesOp::MakeTempFile),
        ("copy_file", FilesOp::CopyFile),
    ] {
        let source = temp.join("source");
        let dest = temp.join("dest");
        let files = FakeFiles::new().with_file(&source, b"hello")
            .with_short_write(op, 1, 2);
        let before = files.list(&temp).unwrap();
        let error = FileError::Other("short write after 2 bytes".into());
        match op {
            FilesOp::WriteNewFile => {
                assert_eq!(files.write_new_file(&temp, "dest", b"hello", None), Err(error), "{name}");
                assert_eq!(files.read_info(&dest), Err(FileError::NotFound), "{name}");
                assert!(files.write_new_file(&temp, "dest", b"hello", None).is_ok(), "{name}");
            }
            FilesOp::MakeTempFile => {
                assert_eq!(files.make_temp_file("probe", "txt", b"hello"), Err(error), "{name}");
                assert_eq!(files.list(&temp).unwrap(), before, "{name}");
                assert!(files.make_temp_file("probe", "txt", b"hello").is_ok(), "{name}");
            }
            FilesOp::CopyFile => {
                assert_eq!(files.copy_file(&source, &dest), Err(error), "{name}");
                assert_eq!(files.read_info(&dest), Err(FileError::NotFound), "{name}");
                assert_eq!(files.copy_file(&source, &dest), Ok(()), "{name}");
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn short_write_panics_for_every_other_op() {
    use FilesOp::*;
    for op in [
        ReadText, ReadHead, ReadNoFollow, ReadSingleLink, List, ResolveDir, MakeTempDir,
        RemoveTempDir, RemoveTempFile, ReadBytes, ReadInfo, ReadLinkInfo, ResolveFile,
        MakeDir, MakeDirAll, MakeLink, RemoveEntry, Rename, Append,
    ] {
        assert!(std::panic::catch_unwind(|| FakeFiles::new().with_short_write(op, 1, 2)).is_err(), "{op:?}");
    }
}
