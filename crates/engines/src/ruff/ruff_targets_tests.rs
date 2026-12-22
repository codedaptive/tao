// codechi:test zut
use super::ruff_targets;
use procio::Cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn ruff_targets_narrows_and_rebases_operands() {
    let rows: [(&str, &str, &[&str], &[&str]); 3] = [
        ("same folder", "/repo/sub", &[], &["check", "."]),
        ("parent folder", "/repo", &[], &["check", "/repo/sub"]),
        ("narrowed parent", "/repo", &["src/a.py", "tests/test_a.py"], &["check", "--force-exclude", &Path::new("/repo/sub").join("./src").display().to_string(), &Path::new("/repo/sub").join("./tests").display().to_string()]),
    ];
    for (name, cwd, only, expected) in rows {
        let mut cmd = Cmd::new("ruff");
        cmd.args = ["check", "."].map(OsString::from).to_vec();
        cmd.cwd = Some(PathBuf::from("/repo/sub"));
        let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
        let got = ruff_targets(cmd, Path::new("/repo/sub"), &only, Path::new(cwd), &ports_fakes::FakeFiles::new());
        assert_eq!(got.cwd, Some(PathBuf::from(cwd)), "{name}");
        assert_eq!(got.args, expected.iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
}
