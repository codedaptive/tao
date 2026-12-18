// codechi:test zit
use super::super::canonical_folder::canonical_folder;
use std::path::Path;

#[test]
fn canonical_folder_rows() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let missing = std::env::temp_dir().join(format!("cctao-canonical-folder-missing-{}", std::process::id()));
    let io_error = std::fs::canonicalize(&missing).unwrap_err();
    let cases = [
        ("existing folder with parent segment", manifest.join("src/.."), Ok(std::fs::canonicalize(manifest).unwrap())),
        (
            "missing folder names the original argument and error",
            missing.clone(),
            Err(format!("cannot resolve the rule file's folder {}: {io_error}", missing.display())),
        ),
    ];
    for (name, folder, expected) in cases {
        assert_eq!(canonical_folder(&folder), expected, "{name}");
    }
}
