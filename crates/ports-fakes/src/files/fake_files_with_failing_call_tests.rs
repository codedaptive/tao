// codechi:test zut
use super::{FakeFiles, FilesOp};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn each_op_fails_its_own_method() {
    use FilesOp::*;
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let source = root.join("source");
    let dest = root.join("dest");
    let fixture = || FakeFiles::new().with_file(&source, b"hello");
    assert_eq!(fixture().read_head(&source, 2), Some(b"he".to_vec()));
    for op in [
        ReadText, ReadHead, ReadNoFollow, ReadSingleLink, ReadStillLinked, List, ResolveDir, MakeTempDir,
        MakeTempFile, WriteNewFile, RemoveTempDir, RemoveTempFile, ReadBytes, ReadInfo,
        ReadLinkInfo, ResolveFile, MakeDir, MakeDirAll, MakeLink, CopyFile, RemoveEntry, Rename, Append,
    ] {
        let files = fixture().with_failing_call(op, 1, FileError::Changed);
        let result = match op {
            ReadText => files.read_text(&source).map(drop),
            ReadHead => {
                assert_eq!(files.read_head(&source, 2), None, "{op:?}");
                continue;
            }
            ReadNoFollow => files.read_no_follow(&root, &source).map(drop),
            ReadSingleLink => files.read_single_link(&root, &source).map(drop),
            ReadStillLinked => files.read_still_linked(&root, &source).map(drop),
            List => files.list(&root).map(drop),
            ResolveDir => files.resolve_dir(&root).map(drop),
            MakeTempDir => files.make_temp_dir("probe").map(drop),
            MakeTempFile => files.make_temp_file("probe", "txt", b"x").map(drop),
            WriteNewFile => files.write_new_file(&root, "dest", b"x", None).map(drop),
            RemoveTempDir => files.remove_temp_dir(&root),
            RemoveTempFile => files.remove_temp_file(&source),
            ReadBytes => files.read_bytes(&source).map(drop),
            ReadInfo => files.read_info(&source).map(drop),
            ReadLinkInfo => files.read_link_info(&source).map(drop),
            ResolveFile => files.resolve_file(&source).map(drop),
            MakeDir => files.make_dir(&dest),
            MakeDirAll => files.make_dir_all(&dest),
            MakeLink => files.make_link(&source, &dest),
            CopyFile => files.copy_file(&source, &dest),
            RemoveEntry => files.remove_entry(&source),
            Rename => files.rename(&source, &dest),
            Append => files.append(&source, b"x"),
        };
        assert_eq!(result, Err(FileError::Changed), "{op:?}");
    }
}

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
