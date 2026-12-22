use ports::{DirEntry, FileError::*, FileKind, Files};
use std::path::Path;

pub(super) fn files_contract_write(files: &impl Files, root: &Path, dir: &Path) {
    let probe = dir.join("probe.txt");
    assert_eq!(files.write_new_file(dir, "probe.txt", b"abc", None), Ok(probe.clone()));
    assert_eq!(files.read_text(&probe), Ok("abc".into()));
    assert_eq!(files.list(dir), Ok(vec![DirEntry { name: "probe.txt".into(), kind: FileKind::File }]));
    assert_eq!(files.write_new_file(dir, "probe.txt", b"other", None), Err(Exists));
    assert_eq!(files.read_text(&probe), Ok("abc".into()), "duplicate write preserved contents");
    for name in ["", ".", "..", "../x", "a/b", probe.to_string_lossy().as_ref()] {
        assert_eq!(files.write_new_file(dir, name, b"abc", None), Err(Outside), "write_new_file {name:?}");
    }
    assert_eq!(files.write_new_file(&root.join("missing"), "probe.txt", b"abc", None), Err(NotFound));
    assert_eq!(files.write_new_file(&root.join("notes.txt"), "probe.txt", b"abc", None), Err(NotAFolder));
    assert_eq!(files.remove_temp_dir(dir), Ok(()));
    assert_eq!(files.read_text(&probe), Err(NotFound));
}
