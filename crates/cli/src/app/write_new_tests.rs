// codechi:test zut
use super::write_new::write_new;
use ports::{FileError, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn write_new_rows() {
    let folder = Path::new(if cfg!(windows) { r"C:\p" } else { "/p" });
    let file = folder.join("ruff.toml.old");
    for (case, files, success, expected) in [
        ("fresh", FakeFiles::new().with_folder(folder), true, Ok("line-length = 99\n".into())),
        (
            "short write",
            FakeFiles::new().with_folder(folder).with_short_write(FilesOp::WriteNewFile, 1, 3),
            false,
            Err(FileError::NotFound),
        ),
        ("existing", FakeFiles::new().with_file(&file, "keep"), false, Ok("keep".into())),
    ] {
        let result = write_new(&files, &file, "line-length = 99\n");
        if success {
            result.expect(case);
        } else {
            let error = result.expect_err(case).to_string();
            assert!(error.contains(&file.display().to_string()), "{case}: {error}");
        }
        assert_eq!(files.read_text(&file), expected, "{case}");
        if case == "fresh" {
            assert_eq!(files.write_new_mode(&file), Some(None), "{case}");
        }
    }
}
