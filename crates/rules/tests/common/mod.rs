use rules::CaseFile;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new(tag: &str) -> TempFolder {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("cctao-rules-zit-{}-{}-{}", std::process::id(), nanos, tag));
        fs::create_dir_all(&path).unwrap();
        TempFolder(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn write_cases(folder: &Path, cases: &[CaseFile]) {
    for case in cases {
        let path = folder.join(&case.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, case.text).unwrap();
    }
}

pub fn scan(rule: &Path, folder: &Path, files: &[&str], id: &str) -> String {
    let mut cmd = procio::Cmd::new("ast-grep");
    cmd.args = vec![
        "scan".into(), "--custom-languages".into(), "ignore".into(),
        "--rule".into(), rule.into(), "--format".into(), "github".into(),
    ];
    cmd.args.extend(files.iter().map(std::ffi::OsString::from));
    cmd.cwd = Some(folder.to_path_buf());
    let output = procio::run(&cmd, &host::SystemClock::default()).unwrap_or_else(|error| panic!("{id}: could not start ast-grep: {error}"));
    assert!(output.code == Some(0) || (output.code == Some(1) && !output.stdout.is_empty()), "{id}: ast-grep failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("{id}: ast-grep output was not UTF-8: {error}"))
}
