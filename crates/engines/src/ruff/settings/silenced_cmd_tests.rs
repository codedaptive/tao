// codechi:test zut
use super::silenced_cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn silenced_cmd_builds_the_isolated_or_configured_run() {
    let sub = Path::new(".").join("sub");
    let rows: [(&str, Option<&str>, &str, &[&str], &[&str], &[&str]); 3] = [
        ("isolated", None, "/repo/sub", &[], &[], &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--isolated", "--select=E7,F401", "."]),
        ("stripped parent", Some("/tmp/copy.toml"), "/repo", &[], &[], &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/tmp/copy.toml", "--select=E7,F401", &sub.display().to_string()]),
        ("override before narrowed targets", Some("/tmp/copy.toml"), "/repo", &["src/a.py"], &["--config=lint.per-file-ignores = {\"src/*\" = [\"ALL\"]}"], &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/tmp/copy.toml", "--select=E7,F401", "--config=lint.per-file-ignores = {\"src/*\" = [\"ALL\"]}", "--force-exclude", &sub.join("./src").display().to_string()]),
    ];
    for (name, config, cwd, only, extra, expected) in rows {
        let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
        let extra: Vec<_> = extra.iter().map(OsString::from).collect();
        let mut commands = silenced_cmd(&["E7", "F401"], Path::new("/repo/sub"), &only, config.map(Path::new), Path::new(cwd), &extra, &ports_fakes::FakeFiles::new());
        let cmd = commands.next().unwrap();
        assert!(commands.next().is_none(), "{name}");
        assert_eq!(cmd.program, OsString::from("ruff"), "{name}");
        assert_eq!(cmd.cwd, Some(PathBuf::from(cwd)), "{name}");
        assert_eq!(cmd.args, expected.iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
}

#[cfg(windows)]
#[test]
fn silenced_cmd_strips_verbatim_disk_from_config() {
    let folder = Path::new(r"C:\repo");
    let mut commands = silenced_cmd(&["F401"], folder, &[], Some(Path::new(r"\\?\C:\tmp\copy.toml")), folder, &[], &ports_fakes::FakeFiles::new());
    let cmd = commands.next().unwrap();
    assert!(cmd.args.contains(&OsString::from(r"--config=C:\tmp\copy.toml")), "{:?}", cmd.args);
}

#[test]
fn silenced_cmd_keeps_target_batch_order() {
    let case = "two 17,000-character folder names exceed 32,767";
    let folder = Path::new("/repo");
    let names = ["z".repeat(17_000), "a".repeat(17_000)];
    let only = names.each_ref().map(|name| RelPath::new(&format!("{name}/main.py")));
    let commands = silenced_cmd(&["F401"], folder, &only, None, folder, &[], &ports_fakes::FakeFiles::new());
    let operands: Vec<_> = commands.map(|cmd| cmd.args[8..].to_vec()).collect();
    assert_eq!(operands, names.map(|name| vec![OsString::from(format!("./{name}"))]), "{case}");
}
