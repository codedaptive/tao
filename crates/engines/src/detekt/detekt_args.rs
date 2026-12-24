use program_path::strip_verbatim_disk;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn detekt_args(
    files: &[PathBuf],
    config: Option<&Path>,
    layer: &Path,
) -> Result<impl Fn(&[OsString], &Path) -> Vec<OsString>, String> {
    let layers: Vec<_> = config.into_iter().chain([layer]).map(strip_verbatim_disk).collect();
    for path in files.iter().chain(&layers) {
        if path.as_os_str().as_encoded_bytes().iter().any(|byte| matches!(byte, b',' | b';')) {
            return Err(format!("cannot give detekt the path {}: detekt splits its paths on `,` and `;`", path.display()));
        }
    }
    let configs = layers.iter().map(|path| path.as_os_str()).collect::<Vec<_>>().join(OsStr::new(","));
    Ok(move |batch: &[OsString], report: &Path| {
        let mut sarif = OsString::from("sarif:");
        sarif.push(strip_verbatim_disk(report));
        vec!["--input".into(), batch.join(OsStr::new(",")), "--config".into(), configs.clone(), "--report".into(), sarif]
    })
}
