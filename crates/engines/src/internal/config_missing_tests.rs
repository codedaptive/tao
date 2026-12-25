// codechi:test zut
use crate::config_missing::config_missing;
use ports::FileError;
use std::path::PathBuf;

#[test]
fn config_missing_cases() {
    let rows = [
        (FileError::NotFound, true),
        (FileError::NotText, false),
        (FileError::NotAFile, true),
        (FileError::NotAFolder, true),
        (FileError::Link, false),
        (FileError::Outside, false),
        (FileError::Exists, false),
        (FileError::Changed, false),
        (FileError::HardLinked, false),
        (FileError::FolderUnreadable(PathBuf::from("/repo/pkg")), false),
        (FileError::Other("permission denied".into()), false),
    ];
    let mut failed = Vec::new();
    for (err, want) in rows {
        let got = config_missing(&err);
        if got != want {
            eprintln!("{err:?}: got {got}, expected {want}");
            failed.push(err);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
