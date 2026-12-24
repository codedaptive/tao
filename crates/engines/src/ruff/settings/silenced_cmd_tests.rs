// codechi:test zut
use super::silenced_cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn silenced_cmd_builds_the_isolated_or_configured_run() {
    let sub = Path::new(".").join("sub");
    let rows: [(&str, Option<&str>, &str, &[&str], &[&str], &[&str]); 3] = [
        ("isolated", None, "/repo/sub", &[], &[], &["check", "--no-cache", "--output-format", "json", "--isolated", "--select=E7,F401", "."]),
        ("stripped parent", Some("/tmp/copy.toml"), "/repo", &[], &[], &["check", "--no-cache", "--output-format", "json", "--config=/tmp/copy.toml", "--select=E7,F401", &sub.display().to_string()]),
        ("override before narrowed targets", Some("/tmp/copy.toml"), "/repo", &["src/a.py"], &["--config=lint.per-file-ignores = {\"src/*\" = [\"ALL\"]}"], &["check", "--no-cache", "--output-format", "json", "--config=/tmp/copy.toml", "--select=E7,F401", "--config=lint.per-file-ignores = {\"src/*\" = [\"ALL\"]}", "--force-exclude", &sub.join("./src").display().to_string()]),
    ];
    for (name, config, cwd, only, extra, expected) in rows {
        let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
        let extra: Vec<_> = extra.iter().map(OsString::from).collect();
        let cmd = silenced_cmd(&["E7", "F401"], Path::new("/repo/sub"), &only, config.map(Path::new), Path::new(cwd), &extra, &ports_fakes::FakeFiles::new());
        assert_eq!(cmd.program, OsString::from("ruff"), "{name}");
        assert_eq!(cmd.cwd, Some(PathBuf::from(cwd)), "{name}");
        assert_eq!(cmd.args, expected.iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
}

#[cfg(windows)]
#[test]
fn silenced_cmd_strips_verbatim_disk_from_config() {
    let folder = Path::new(r"C:\repo");
    let cmd = silenced_cmd(&["F401"], folder, &[], Some(Path::new(r"\\?\C:\tmp\copy.toml")), folder, &[], &ports_fakes::FakeFiles::new());
    assert!(cmd.args.contains(&OsString::from(r"--config=C:\tmp\copy.toml")), "{:?}", cmd.args);
}
