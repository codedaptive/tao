// codechi:test zut
use super::kept_foreign::kept_foreign;
use crate::RecordEntry;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn kept_foreign_reports_only_unrecorded_files() {
    let path = Path::new("bin/cctao");
    let present = || FakeFiles::new().with_file(path, b"binary");
    for (case, files, placed, expected, output) in [
        ("absent", FakeFiles::new(), vec![], Ok(false), ""),
        ("recorded", present(), vec![RecordEntry::File(path.to_owned())], Ok(false), ""),
        (
            "unrecorded",
            present(),
            vec![],
            Ok(true),
            "kept bin/cctao: it was not placed by cctao install; move it away and run cctao install again\n",
        ),
        (
            "link info failed",
            present().with_failing_call(FilesOp::ReadLinkInfo, 1, FileError::Other("denied".into())),
            vec![],
            Err(ErrorKind::Other),
            "",
        ),
    ] {
        let mut out = Vec::new();
        assert_eq!(kept_foreign(&files, path, &placed, &mut out).map_err(|e| e.kind()), expected, "{case}");
        assert_eq!(out, output.as_bytes(), "{case}");
    }
}
